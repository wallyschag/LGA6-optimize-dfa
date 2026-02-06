use std::collections::{HashMap, HashSet};
use std::{env, fs::read_to_string};

type State = usize;

// DFA Struct for ease of parsing
#[derive(Debug)]
struct DFA {
    states: HashSet<State>,                //All states
    cols: usize,                           //Number of columns
    trans: HashMap<(State, usize), State>, //Transitions
    non_accept: HashSet<State>,            //Non Accept
    accept: HashSet<State>,                //Accept states
    sigma: HashSet<usize>,                 //Alphabet
}

impl DFA {
    fn new() -> DFA {
        DFA {
            states: HashSet::new(),
            cols: 0,
            trans: HashMap::new(),
            non_accept: HashSet::new(),
            accept: HashSet::new(),
            sigma: HashSet::new(),
        }
    }

    fn add_state(&mut self, state: State, is_accepting: bool) {
        self.states.insert(state);
        if is_accepting {
            self.accept.insert(state);
        }
    }

    fn add_transition(&mut self, from: State, col: usize, to: State) {
        self.trans.insert((from, col), to);
    }
}

// Hopcroft algorithm
fn merge_states(mut dfa: DFA) -> DFA {
    // let M be an empty set
    let mut m = Vec::new();
    // let L be an empty stack
    let mut l = Vec::new();

    // push ({ accepting states of D}, Σ) onto L
    l.push((dfa.accept.clone(), dfa.sigma.clone()));
    // push ({ non-accepting states of D}, Σ) onto L
    l.push((dfa.non_accept.clone(), dfa.sigma.clone()));

    // while ( |L| > 0 )
    while l.len() > 0 {
        // S,C ← pop L
        let pair = l.pop().unwrap();
        let big_s = pair.0;
        let mut big_c = pair.1;

        // remove an element c from C
        let c = big_c.iter().next().unwrap().clone();
        big_c.remove(&c);

        // Partition states s in S by T [s][c] into sets X1, X2, X3, . . . , Xk
        let mut partitions: HashMap<Option<State>, HashSet<State>> = HashMap::new();
        for &state in &big_s {
            let destination = dfa.trans.get(&(state, c)).copied();
            partitions
                .entry(destination)
                .or_insert_with(HashSet::new)
                .insert(state);
        }

        // foreach ( Xi of X1, X2, X3, . . . , Xk with |Xi| > 1 )
        for (_, partition) in partitions {
            if partition.len() > 1 {
                // if ( C == empty set )
                if big_c.is_empty() {
                    // add Xi to M
                    m.push(partition);
                } else {
                    // push (Xi,C) onto L
                    l.push((partition, big_c.clone()));
                }
            }
        }
    }

    // After this point in merged_states I'm not really sure what is happening...
    // The Pseudo code for this part is really confusing
    // Shout outs to daddy claude
    let mut state_map = HashMap::new();
    for s in &m {
        let representative = *s.iter().min().unwrap();
        for &state in s {
            state_map.insert(state, representative);
        }
    }

    let mut new_trans = HashMap::new();
    for ((from, col), to) in &dfa.trans {
        let new_from = state_map.get(from).copied().unwrap_or(*from);
        let new_to = state_map.get(to).copied().unwrap_or(*to);
        new_trans.insert((new_from, *col), new_to);
    }
    dfa.trans = new_trans;

    let merged_states: HashSet<State> = m
        .iter()
        .flat_map(|merge_set| {
            let representative = *merge_set.iter().min().unwrap();
            merge_set
                .iter()
                .filter(move |&&s| s != representative)
                .copied()
        })
        .collect();

    dfa.states.retain(|s| !merged_states.contains(s));
    dfa.accept.retain(|s| !merged_states.contains(s));
    dfa.non_accept.retain(|s| !merged_states.contains(s));

    dfa
}

// Helper function to parse one line of the input file
fn parse_line(line: &str) -> Result<(bool, State, Vec<String>), String> {
    let tokens: Vec<&str> = line.split_whitespace().collect();

    if tokens.len() < 2 {
        return Err(String::from("Line too short"));
    }

    let is_accepting = match tokens[0] {
        "+" => true,
        "-" => false,
        _ => return Err(String::from("First token must be + or -")),
    };

    let state: State = match tokens[1].parse() {
        Ok(num) => num,
        Err(_) => return Err(String::from("Invalid state number")),
    };

    let transitions: Vec<String> = tokens[2..].iter().map(|&s| String::from(s)).collect();

    Ok((is_accepting, state, transitions))
}

// Parses table from file and outputs DFA struct.
// Implements parse_line() for every line
fn parse_table(filename: &str) -> DFA {
    let mut dfa = DFA::new();
    let mut cols: usize = 0;
    for line in read_to_string(filename).unwrap().lines() {
        match parse_line(line) {
            Ok((accepting, state, trans)) => {
                dfa.add_state(state, accepting);
                cols = trans.len();
                for i in 0..trans.len() {
                    if trans[i] == "E" {
                        continue;
                    }
                    dfa.add_transition(
                        state,
                        i,
                        trans[i]
                            .trim()
                            .parse::<usize>()
                            .expect("Error: Cannot be converted to usize"),
                    );
                }
            }
            Err(e) => println!("Error: {}", e),
        }
    }
    dfa.cols = cols;
    dfa.non_accept = dfa.states.difference(&dfa.accept).cloned().collect();
    dfa.sigma = (0..dfa.cols).collect();
    dfa
}

// Write DFA struct in the form required for file
// Claude generated
fn write_dfa(dfa: &DFA, filename: &str) -> std::io::Result<()> {
    use std::fs::File;
    use std::io::Write;

    let mut file = File::create(filename)?;

    let mut states_vec: Vec<State> = dfa.states.iter().copied().collect();
    states_vec.sort();

    for state in states_vec {
        let accept_char = if dfa.accept.contains(&state) {
            "+"
        } else {
            "-"
        };
        write!(file, "{} {}", accept_char, state)?;

        for col in 0..dfa.cols {
            match dfa.trans.get(&(state, col)) {
                Some(next) => write!(file, " {}", next)?,
                None => write!(file, " E")?,
            }
        }
        writeln!(file)?;
    }

    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut dfa = parse_table(args[1].trim());

    loop {
        let original_state_count = dfa.states.len();
        // T ′ ← MergeStates ( T )
        dfa = merge_states(dfa);

        // if ( |T | = |T ′| )
        if dfa.states.len() == original_state_count {
            // break loop
            break;
        }
    }

    write_dfa(&dfa, &args[2]).expect("Failed to write output file");
}
