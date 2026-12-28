//! PDU framing (RFC 7143 section 11.2), without digests.

/// Length of the Basic Header Segment.
pub const BHS_LEN: usize = 48;
/// The reserved value of the Initiator Task Tag and the Target Transfer Tag.
pub const RESERVED_TAG: u32 = 0xffff_ffff;

/// Initiator opcodes.
pub mod opcode {
    pub const NOP_OUT: u8 = 0x00;
    pub const SCSI_COMMAND: u8 = 0x01;
    pub const TASK_REQUEST: u8 = 0x02;
    pub const LOGIN_REQUEST: u8 = 0x03;
    pub const TEXT_REQUEST: u8 = 0x04;
    pub const DATA_OUT: u8 = 0x05;
    pub const LOGOUT_REQUEST: u8 = 0x06;
    pub const SNACK_REQUEST: u8 = 0x10;

    pub const NOP_IN: u8 = 0x20;
    pub const SCSI_RESPONSE: u8 = 0x21;
    pub const TASK_RESPONSE: u8 = 0x22;
    pub const LOGIN_RESPONSE: u8 = 0x23;
    pub const TEXT_RESPONSE: u8 = 0x24;
    pub const DATA_IN: u8 = 0x25;
    pub const LOGOUT_RESPONSE: u8 = 0x26;
    pub const REJECT: u8 = 0x3f;
}

/// One PDU: header, additional header segments and data segment without its padding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pdu {
    pub bhs: [u8; BHS_LEN],
    pub ahs: Vec<u8>,
    pub data: Vec<u8>,
}

impl Pdu {
    /// A PDU with the given opcode byte and flag byte and everything else zero.
    pub fn new(opcode: u8, flags: u8) -> Self {
        let mut bhs = [0; BHS_LEN];
        bhs[0] = opcode;
        bhs[1] = flags;
        Pdu {
            bhs,
            ahs: Vec::new(),
            data: Vec::new(),
        }
    }

    pub fn opcode(&self) -> u8 {
        self.bhs[0] & 0x3f
    }

    /// The I bit of a request.
    pub fn immediate(&self) -> bool {
        self.bhs[0] & 0x40 != 0
    }

    pub fn flags(&self) -> u8 {
        self.bhs[1]
    }

    pub fn u16_at(&self, offset: usize) -> u16 {
        u16::from_be_bytes(self.array(offset))
    }

    pub fn u32_at(&self, offset: usize) -> u32 {
        u32::from_be_bytes(self.array(offset))
    }

    /// `N` header bytes from `offset`.
    ///
    /// # Panics
    /// If the field does not lie in the header; offsets are constants of the caller.
    pub fn array<const N: usize>(&self, offset: usize) -> [u8; N] {
        let mut out = [0; N];
        out.copy_from_slice(&self.bhs[offset..offset + N]);
        out
    }

    pub fn put_u16(&mut self, offset: usize, value: u16) {
        self.bhs[offset..offset + 2].copy_from_slice(&value.to_be_bytes());
    }

    pub fn put_u32(&mut self, offset: usize, value: u32) {
        self.bhs[offset..offset + 4].copy_from_slice(&value.to_be_bytes());
    }

    pub fn itt(&self) -> u32 {
        self.u32_at(16)
    }

    /// Append the wire form to `out`, setting TotalAHSLength and DataSegmentLength from the segments.
    pub fn encode_into(&self, out: &mut Vec<u8>) {
        encode_segments(&self.bhs, &self.ahs, &self.data, out);
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        self.encode_into(&mut out);
        out
    }
}

/// Append a PDU whose data segment is borrowed. The lengths must fit their fields: at most 1020 bytes of AHS and 2^24 - 1 of data.
pub fn encode_segments(bhs: &[u8; BHS_LEN], ahs: &[u8], data: &[u8], out: &mut Vec<u8>) {
    debug_assert!(ahs.len().div_ceil(4) <= 0xff && data.len() <= 0x00ff_ffff);
    let start = out.len();
    out.extend_from_slice(bhs);
    out[start + 4] = ahs.len().div_ceil(4) as u8;
    out[start + 5..start + 8].copy_from_slice(&(data.len() as u32).to_be_bytes()[1..]);
    for segment in [ahs, data] {
        out.extend_from_slice(segment);
        out.resize(out.len() + padding(segment.len()), 0);
    }
}

fn padding(length: usize) -> usize {
    (4 - length % 4) % 4
}

/// The data segment announced by a header is longer than the receiver accepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DataTooLong(pub usize);

/// Collects PDUs from a byte stream. It never holds more than one PDU of at most the accepted size.
#[derive(Debug)]
pub struct Assembler {
    buffer: Vec<u8>,
    max_data: usize,
}

impl Assembler {
    pub fn new(max_data: usize) -> Self {
        Assembler {
            buffer: Vec::new(),
            max_data,
        }
    }

    /// Consume bytes from the front of `input` until one PDU is complete or `input` is empty.
    pub fn next(&mut self, input: &mut &[u8]) -> Result<Option<Pdu>, DataTooLong> {
        self.fill(input, BHS_LEN);
        if self.buffer.len() < BHS_LEN {
            return Ok(None);
        }
        let ahs = usize::from(self.buffer[4]) * 4;
        let data = usize::from(self.buffer[5]) << 16
            | usize::from(self.buffer[6]) << 8
            | usize::from(self.buffer[7]);
        if data > self.max_data {
            return Err(DataTooLong(data));
        }
        let total = BHS_LEN + ahs + data + padding(data);
        self.fill(input, total);
        if self.buffer.len() < total {
            return Ok(None);
        }
        let mut bhs = [0; BHS_LEN];
        bhs.copy_from_slice(&self.buffer[..BHS_LEN]);
        let start = BHS_LEN + ahs;
        let pdu = Pdu {
            bhs,
            ahs: self.buffer[BHS_LEN..start].to_vec(),
            data: self.buffer[start..start + data].to_vec(),
        };
        self.buffer.clear();
        Ok(Some(pdu))
    }

    fn fill(&mut self, input: &mut &[u8], wanted: usize) {
        let take = wanted.saturating_sub(self.buffer.len()).min(input.len());
        let (head, tail) = input.split_at(take);
        self.buffer.extend_from_slice(head);
        *input = tail;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_in_single_bytes() {
        let mut pdu = Pdu::new(opcode::NOP_OUT | 0x40, 0x80);
        pdu.ahs = vec![0, 1, 2, 3];
        pdu.data = b"hello".to_vec();
        pdu.put_u32(16, 7);
        let wire = pdu.encode();
        assert_eq!(wire.len(), 48 + 4 + 8);
        let mut assembler = Assembler::new(8192);
        let mut found = None;
        for byte in &wire {
            let mut input = std::slice::from_ref(byte);
            found = assembler.next(&mut input).unwrap();
        }
        let found = found.unwrap();
        assert_eq!((found.ahs, found.data), (pdu.ahs, pdu.data));
        assert_eq!(found.bhs[4..8], [1, 0, 0, 5]);
    }

    #[test]
    fn oversized_data_is_refused_from_the_header_alone() {
        let mut header = [0; BHS_LEN];
        header[5] = 0xff;
        let mut input = &header[..];
        assert_eq!(
            Assembler::new(8192).next(&mut input),
            Err(DataTooLong(0xff0000))
        );
    }
}
