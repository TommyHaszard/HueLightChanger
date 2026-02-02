use crate::types::{ClientResponse, ErrorOutput, Light, Room, Scene};
use std::io::{self, Write};

pub fn print_lights(lights: &[Light]) {
    let stdout = io::stdout();
    let mut handle = stdout.lock();
    for light in lights {
        let json = serde_json::to_string(light).unwrap();
        writeln!(handle, "{}", json).ok();
    }
}

pub fn print_rooms(rooms: &[Room]) {
    let stdout = io::stdout();
    let mut handle = stdout.lock();
    for room in rooms {
        let json = serde_json::to_string(room).unwrap();
        writeln!(handle, "{}", json).ok();
    }
}

pub fn print_scenes(scenes: &[Scene]) {
    let stdout = io::stdout();
    let mut handle = stdout.lock();
    for scene in scenes {
        let json = serde_json::to_string(scene).unwrap();
        writeln!(handle, "{}", json).ok();
    }
}

pub fn print_light(light: &Light) {
    println!("{}", serde_json::to_string(light).unwrap());
}

pub fn print_response(result: &ClientResponse) {
    println!("{}", serde_json::to_string(result).unwrap());
}

pub fn print_error(error: &str, message: &str, suggestions: Vec<String>) {
    let err = ErrorOutput {
        error: error.to_string(),
        message: message.to_string(),
        suggestions,
    };
    eprintln!("{}", serde_json::to_string(&err).unwrap());
}
