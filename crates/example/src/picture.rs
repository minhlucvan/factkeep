//! Small pictures, so that no binary file lies in the repository.

const SIDE: u32 = 48;

/// A round seed on paper, as a whole PNG file.
pub fn seed(number: u32) -> Vec<u8> {
    let color = [90 + (number * 37 % 120), 60 + (number * 53 % 130), 40 + (number * 71 % 90)];
    let mut rows = Vec::new();
    for y in 0..SIDE {
        rows.push(0);
        for x in 0..SIDE {
            let (dx, dy) = (x.abs_diff(SIDE / 2), y.abs_diff(SIDE / 2));
            let is_seed = dx * dx + dy * dy < 200 + number * 13;
            rows.extend(if is_seed { color.map(byte) } else { [244, 240, 230] });
        }
    }
    let mut file = b"\x89PNG\r\n\x1a\n".to_vec();
    let size = SIDE.to_be_bytes();
    chunk(&mut file, *b"IHDR", &[&size[..], &size, &[8, 2, 0, 0, 0]].concat());
    chunk(&mut file, *b"IDAT", &stored(&rows));
    chunk(&mut file, *b"IEND", &[]);
    file
}

fn byte(number: u32) -> u8 {
    u8::try_from(number).unwrap_or(u8::MAX)
}

fn chunk(file: &mut Vec<u8>, name: [u8; 4], content: &[u8]) {
    let named = [&name[..], content].concat();
    file.extend(u32::try_from(content.len()).unwrap_or(u32::MAX).to_be_bytes());
    file.extend(&named);
    file.extend((!named.iter().fold(u32::MAX, |sum, byte| crc(sum, *byte))).to_be_bytes());
}

fn crc(sum: u32, byte: u8) -> u32 {
    (0..8).fold(sum ^ u32::from(byte), |sum, _| if sum & 1 == 1 { sum >> 1 ^ 0xedb8_8320 } else { sum >> 1 })
}

/// The bytes in the format of zlib, but not made smaller. They must fit into one block.
fn stored(bytes: &[u8]) -> Vec<u8> {
    let length = u16::try_from(bytes.len()).unwrap_or(u16::MAX);
    let mut all = vec![0x78, 0x01, 0x01];
    all.extend(length.to_le_bytes());
    all.extend((!length).to_le_bytes());
    all.extend(bytes);
    let (one, two) = bytes.iter().fold((1, 0), |(one, two), byte| {
        let one = (one + u32::from(*byte)) % 65_521;
        (one, (two + one) % 65_521)
    });
    all.extend((two << 16 | one).to_be_bytes());
    all
}
