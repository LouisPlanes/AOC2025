use crate::day10::Indicator::{Off, On};
use anyhow::Result;
use std::cmp::{PartialEq};
use std::collections::VecDeque;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::time::Instant;
use rayon::prelude::*;

struct Machine {
    diagram: Vec<Indicator>,
    wiring: Vec<Vec<usize>>,
    joltages: Vec<usize>,
}
impl Machine {
    pub fn from_string(input: String) -> Self {
        let mut splitted = input.split_whitespace();

        let diagram: Vec<Indicator> = if let Some(diagram) = splitted.next() {
            let mut chars = diagram.chars();
            //suppression des bracket encadrants
            chars.next();
            chars.next_back();

            chars.map(Indicator::from_char).collect()
        } else {
            panic!("line should not be empty")
        };

        let joltages: Vec<usize> = if let Some(joltages) = splitted.next_back() {
            let mut chars = joltages.chars();
            chars.next();
            chars.next_back();
            chars
                .as_str()
                .split(',')
                .map(|x| x.parse().expect("joltages should be numbers"))
                .collect()
        } else {
            panic!("line should have at least 2 parts")
        };

        let mut wiring: Vec<Vec<usize>> = splitted
            .map(|wiring| {
                let mut chars = wiring.chars();
                //suppression des bracket encadrants
                chars.next();
                chars.next_back();

                chars
                    .as_str()
                    .split(',')
                    .map(|x| x.parse().expect("connections should be numbers"))
                    .collect()
            })
            .collect();
        wiring.sort_by(|x1, x2| {x2.len().cmp(&x1.len())});

        Machine {
            diagram,
            wiring,
            joltages,
        }
    }
}
#[derive(Clone, Debug, Copy)]
enum Indicator {
    On,
    Off,
}

impl Indicator {
    pub fn from_char(input: char) -> Indicator {
        match input {
            '.' => Off,
            '#' => On,
            _ => panic!("Indicator should be build out of # of ."),
        }
    }

    pub fn switch(self) -> Self {
        match self {
            On => Off,
            Off => On,
        }
    }
}

impl PartialEq for Indicator {
    fn eq(&self, other: &Self) -> bool {
        matches!((self, other), (On, On) | (Off, Off))
    }
}

impl PartialEq<Indicator> for &Indicator {
    fn eq(&self, other: &Indicator) -> bool {
        matches!((self, other), (On, On) | (Off, Off))
    }
}

//recherche en profondeur via fonction récursive
fn calculate_joltage(current: Vec<usize>, machine: &Machine, slice: &[Vec<usize>], depth: usize) -> Option<usize> {
    let depth= depth + 1;


    'outer: for wiring in 0..slice.len() {
        let mut new = current.clone();

        for cable_id in &slice[wiring] {
            new[*cable_id] += 1;
        }

        let mut any_wrong = false;
        for (index, new) in new.iter().enumerate() {
            let target = machine.joltages[index];
            if *new > target {
                //si on a dépassé un compteur on élague l'arbre de recherche
                continue 'outer;
            }
            if *new != target {
                any_wrong = true;
            }
        }
        if !any_wrong {
            // on a trouvé une bonne combinaison, on est sur une feuille
            return Some(depth);
        }

        if let Some(result) = calculate_joltage(new, machine,&slice[wiring..], depth){
            return Some(result)
        }
    }

    None
}

pub fn execute() -> Result<()> {
    let file = File::open("ressources/day10")?;
    // let file = File::open("ressources/day10example")?;


    let reader = BufReader::new(file);
    let machines: Vec<Machine> = reader
        .lines()
        .map(|line| Machine::from_string(line.expect("line should be read")))
        .collect();

    let now = Instant::now();
    let result_part1: usize = machines
        .par_iter()
        .map(|machine|{
            //recherche en largeur
            let mut searched: VecDeque<(usize, Vec<Indicator>)> =
                VecDeque::from([(0, machine.diagram.clone())]);

            loop {
                let current = searched.pop_back().expect("searched should not be empty");

                for wiring in &machine.wiring {
                    let count = current.0 + 1;
                    let mut new = current.1.clone();

                    for cable in wiring {
                        new[*cable] = new[*cable].switch();
                    }
                    if !new.contains(&On) {
                        return count;
                    }
                    searched.push_front((count, new))
                }
            }
        })
        .sum();

    let elapsed = now.elapsed();
    println!("result part 1 = {}, time elapsed: {:.2?}", result_part1, elapsed);

    let now = Instant::now();
    let result_part2: usize = machines
        .par_iter()
        // .iter()
        .enumerate()
        .map(|(index, machine)|{
            println!("begining calculations for machine n°{}", index + 1);
            let now = Instant::now();
            let result = calculate_joltage(vec![0; machine.joltages.len()], machine, &machine.wiring, 0).expect("a result should have been found");
            let elapsed = now.elapsed();
            println!("result for machine n°{} = {result}, in {:.2?}", index + 1, elapsed);
            result
        })
        .sum();

    let elapsed = now.elapsed();
    println!("result part 2 = {}, time elapsed: {:.2?}", result_part2, elapsed);
    Ok(())
}
