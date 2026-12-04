use std::fs::File;
use std::io::Read;


static MOV_MAT: [[usize; 6]; 6] = [
    [5,0,1,2,3,4],
    [4,5,0,1,2,3],
    [3,4,5,0,1,2],
    [2,3,4,5,0,1],
    [1,2,3,4,5,0],
    [0,1,2,3,4,5],
];


fn create_char_map() -> [usize; 255] {
    let mut char_map = [0; 255];
    char_map['r' as usize] = 0;
    char_map['o' as usize] = 1;
    char_map['y' as usize] = 2;
    char_map['g' as usize] = 3;
    char_map['b' as usize] = 4;
    char_map['v' as usize] = 5;
    char_map
}

fn main() {

    let input_path = std::env::args_os().nth(1).expect("No input file specified");
    
    let mut buf = [0u8; 256];
    let mut file = File::open(input_path).expect("Failed to open input file");

    let mut bytes_read = 1;

    let char_map = create_char_map();
    let mut movement = 0;
    let mut prev_char = 0;

    while bytes_read != 0 {
        bytes_read = file.read(&mut buf).expect("Failed to read file");

        for idx in 0..bytes_read {
            if buf[idx] == '\n' as u8 {
                continue;
            }
            let curr_char = char_map[buf[idx] as usize];
            let curr_movement = MOV_MAT[prev_char][curr_char] + 1;
            movement += curr_movement;
            prev_char = curr_char;
        }
    }

    println!("{movement}");


}
