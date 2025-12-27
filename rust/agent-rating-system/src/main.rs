use std::io::{self, BufRead, BufReader};

use crate::application::AgentRatingApplication;

mod application;
mod agent_rating_repository;
mod agent_rating_service;

fn main() {
    let mut application = AgentRatingApplication::new();
    let mut reader = BufReader::new(io::stdin());

    let mut line = String::new();
    loop {
        let bytes = reader.read_line(&mut line).unwrap();
        if bytes == 0 {
            break;
        }

        let fields: Vec<&str> = line.trim().split(' ').collect();
        println!("{:?}", fields);
        let cmd = fields[0].to_lowercase();
        if cmd == "add" {
            let agent_id: u32 = fields[1].parse().unwrap();
            let rating: u8 = fields[2].parse().unwrap();
            application.add_agent_rating(agent_id, rating);
        } else if cmd == "top" {
            application.get_agents_rating_desc();
        } else {
            eprintln!("CMD not supported");
        }
        line.clear();
    }
}
