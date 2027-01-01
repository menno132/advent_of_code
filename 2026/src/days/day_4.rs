use std::str::Lines;
use core::range::Range;
use std::collections::HashMap;

pub fn solve(input: String, part: u8) -> u64 {
    let input = input.lines();
    match part {
        1 => return part_1(input),
        2 => return part_2(input),
        _ => panic!("Only 1 or 2 are valid entries")
    }
}

fn instruction_possible(barcode: &str, instruction_length: usize) -> bool {
    let mut instruction: Vec<char> = vec!['?'; instruction_length];
    for (position, color) in barcode.chars().enumerate() {
        let instruction_color = instruction[position % instruction_length];
        if instruction_color == color || color == '?' {
            continue;
        }
        if instruction_color == '?' {
            instruction[position % instruction_length] = color;
        }
        else {
            return false;
        }
    }
    return true;
}

fn find_shortest_instruction(barcode: &str) -> Option<u64> {
    for instruction_length in Range::from(1..barcode.len()+1) {
        if instruction_possible(barcode, instruction_length) {
            return Some(instruction_length as u64);
        }
    }
    return None;
}

fn part_1(input: Lines) -> u64 {
    let mut total_instructions = 0;
    for barcode in input {
        if let Some(instruction_length) = find_shortest_instruction(barcode) {
            total_instructions += instruction_length;
        }
    }
    return total_instructions;
}

fn part_2(input: Lines) -> u64 {
    let mut barcode = String::new();
    for line in input {
        barcode.push_str(line);
    }
    let mut total_instructions = 0;
    if let Some(instruction_length) = find_shortest_instruction(&barcode) {
        total_instructions += instruction_length;
    }
    return total_instructions;
}