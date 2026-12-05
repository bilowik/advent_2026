use std::io::{BufRead, BufReader};

trait TableIndex {
    fn has_tree(&self, x: usize, y: usize) -> bool;
}

impl TableIndex for Vec<Vec<char>> {
    fn has_tree(&self, x: usize, y: usize) -> bool {
        self[y][x] == '#'
    }
}


fn main() {
    let input_path = std::env::args_os().nth(1).expect("Missing input file path");
    
    let input_file = std::fs::File::open(input_path).expect("Failed to open input file");
    let reader = BufReader::new(input_file);
    let mut table: Vec<Vec<char>> = Vec::new();

    reader.lines().for_each(|row| table.push(row.expect("IO Error").chars().collect()));

    let mut square_count = 0;
    for y in 0..table.len() {
        for x in 0..table[y].len() {
            if table[y][x] == '#' {
                for next_x in (x + 1)..table[y].len() {
                    if table[y][next_x] == '#' {
                        square_count += check_for_square(&table, (x, y), next_x);
                    }
                }
            }
        }

    }

    println!("{square_count}")

}


fn check_for_square(table: &Vec<Vec<char>>, point_1: (usize, usize), point_2: usize) -> usize {
    println!("Checking ({}, {}) and ({}, {})", point_1.0, point_1.1, point_1.0, point_2);
    let point_3 = (point_1.0, point_1.1 + (point_2 - point_1.0));
    let point_4 = (point_2, point_1.1 + (point_2 - point_1.0));
    if point_4.1 >= table.len() {
        0
    }
    else if table.has_tree(point_3.0, point_3.1) && table.has_tree(point_4.0, point_4.1) {
        println!("Square found at following coords: ({}, {}), ({}, {})", point_1.0, point_1.1, point_4.0, point_4.1);
        1
    }
    else {
        0
    }
}


