fn rle_encode(input: &[u8]) -> Vec<u8> {
    if input.is_empty() {
        return Vec::new();
    }

    let mut encoded = Vec::new();
    let mut current = input[0];
    let mut count: u8 = 1;

    for &byte in &input[1..] {
        if byte == current && count < u8::MAX {
            count += 1;
        } else {
            encoded.push(count);
            encoded.push(current);
            current = byte;
            count = 1;
        }
    }

    // push the final run
    encoded.push(count);
    encoded.push(current);

    encoded
}

fn rle_decode(encoded: &[u8]) -> Vec<u8> {
    let mut decoded = Vec::new();

    if encoded.len() % 2 != 0 {
        panic!("Invalid RLE data: length must be even");
    }

    for pair in encoded.chunks_exact(2) {
        let count = pair[0];
        let byte = pair[1];

        for _ in 0..count {
            decoded.push(byte);
        }
    }

    decoded
}

fn main() {
    // Arbitrary raw bytes (not a string — true binary data)
    let data: Vec<u8> = vec![
        1, 1, 1, 1,
        2, 2,
        255, 255, 255,
        0, 0, 0, 0, 0,
        42
    ];

    println!("Original bytes: {:?}", data);

    let encoded = rle_encode(&data);
    println!("Encoded bytes:  {:?}", encoded);

    let decoded = rle_decode(&encoded);
    println!("Decoded bytes:  {:?}", decoded);

    // Ensure decoded output matches original byte-for-byte
    assert_eq!(data, decoded);

    println!("✅ RLE encode/decode successful and preserved raw bytes.");
}
