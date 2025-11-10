// use std::io::{BufReader, Read, Result};

// struct RotDecoder<R: Read> {
//     input: R,
//     rot: u8,
// }

// impl<R: Read> RotDecoder<R> {
//     fn read_to_string(&mut self, result: &mut String) -> Result<usize> {
//         let mut buf: [u8; 256] = [0u8; 256];
//         let size = self.input.read(&mut buf);
//         let size = match size {
//             Ok(buf_size) => buf_size,
//             Err(err) => return Err(err),
//         };

//         for i in 0..size {
//             let byte = buf[i];
//             if !byte.is_ascii_alphabetic() {
//                 result.push(byte.into());
//                 continue;
//             }

//             if byte.is_ascii_uppercase() {
//                 let to_rotate = byte;
//                 let rotated = to_rotate + 13;
//                 let wrapped = if rotated > 90 { rotated - 26 } else { rotated };
//                 result.push(wrapped.into());
//             }

//             if byte.is_ascii_lowercase() {
//                 let to_rotate = byte;
//                 let rotated = to_rotate + 13;
//                 let wrapped = if rotated > 122 { rotated - 26 } else { rotated };
//                 result.push(wrapped.into());
//             }
//         };

//         Ok(result.len())

//     }
    
//     fn read(&mut self, result: &mut [u8; 256]) -> Result<usize> {
//         let mut buf: [u8; 256] = [0u8; 256];
//         let size = self.input.read(&mut buf);
//         let size = match size {
//             Ok(buf_size) => buf_size,
//             Err(err) => return Err(err),
//         };

//         for i in 0..size {
//             let byte = buf[i];
//             if !byte.is_ascii_alphabetic() {
//                 result[i] = byte;
//                 continue;
//             }

//             if byte.is_ascii_uppercase() {
//                 let to_rotate = byte;
//                 let rotated = to_rotate + 13;
//                 let wrapped = if rotated > 90 { rotated - 26 } else { rotated };
//                 result[i] = wrapped;
//             }

//             if byte.is_ascii_lowercase() {
//                 let to_rotate = byte;
//                 let rotated = to_rotate + 13;
//                 let wrapped = if rotated > 122 { rotated - 26 } else { rotated };
//                 result[i] = wrapped;
//             }
//         };

//         Ok(result.len())
//     }
// }

// #[cfg(test)]
// mod test {
//     use super::*;

//     #[test]
//     fn joke() {
//         let mut rot = RotDecoder {
//             input: "Gb trg gb gur bgure fvqr!".as_bytes(), 
//             rot: 13
//         };

//         let mut result = String::new();
//         rot.read_to_string(&mut result).unwrap();
//         assert_eq!(&result, "To get to the other side!");
//     }

//     #[test]
//     fn binary() {
//         let input: Vec<u8> = (0..=255u8).collect();
//         let mut rot = RotDecoder::<&[u8]> {
//             input: input.as_slice(),
//             rot: 13
//         };
//         let mut buf = [0u8; 256];
//         assert_eq!(rot.read(&mut buf).unwrap(), 256);
//         for i in 0..=255 {
//             if input[i] != buf[i] {
//                 assert!(input[i].is_ascii_alphabetic());
//                 assert!(buf[i].is_ascii_alphabetic());
//             }
//         }
//     }
// }

// fn main() {
//     println!("HELLO WORLD AND HELLO THE END");

//     let stri = "A".as_bytes();
//     dbg!(stri);
// }

use std::io::Read;

struct RotDecoder<R: Read> {
    input: R,
    rot: u8,
}

impl<R: Read> Read for RotDecoder<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let size = self.input.read(buf)?;
        for b in &mut buf[..size] {
            if b.is_ascii_alphabetic() {
                let base = if b.is_ascii_uppercase() { 'A' } else { 'a' } as u8;
                *b = (*b - base + self.rot) % 26 + base;
            }
        }
        Ok(size)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn joke() {
        let mut rot =
            RotDecoder { input: "Gb trg gb gur bgure fvqr!".as_bytes(), rot: 13 };
        let mut result = String::new();
        rot.read_to_string(&mut result).unwrap();
        assert_eq!(&result, "To get to the other side!");
    }

    #[test]
    fn binary() {
        let input: Vec<u8> = (0..=255u8).collect();
        let mut rot = RotDecoder::<&[u8]> { input: input.as_slice(), rot: 13 };
        let mut buf = [0u8; 256];
        assert_eq!(rot.read(&mut buf).unwrap(), 256);
        for i in 0..=255 {
            if input[i] != buf[i] {
                assert!(input[i].is_ascii_alphabetic());
                assert!(buf[i].is_ascii_alphabetic());
            }
        }
    }
}

fn main() {
    
}