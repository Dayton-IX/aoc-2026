use std::{collections::HashMap, isize, iter, usize};

const PUZZLE_INPUT: &str = "ryvgrvvyoovvoyygyrvogorovroogoyoryyyrgvovrvoyovgovovorygvggooogrryvygrvggrgroyvvgvoyororooyroorroygvvrrryyyvgvvooyvvyvgrgogoorrvvgvyvooyvgrvovoygrryroovoogvrgyyogrryyyoovvoyyyyyvyovvooyvvoyggyoooryyryoyoyryygrovoovrooyrgogorovvrovgrvyoorvoyyovyoyroorrrvgvogyyoovoovgryrgoogovrgvoyvvoorvoovvrgyroogrovoyooyvrvgryorgyoogyvgrryggrggrvovovvroygovgyvororvgrgyroorvgvyrgvoorryroyoygovovygoorryyoooggoooyoygvgvrgooovoyovoryvrorrorgygyrgogyrgggyyooovvygoyogvvoogrgoorrovvovovggvroyrvgvvvooyvovrooyroorvyyyyoygoyooogyogvvoygyrvrrroyrvoooooryovvyryovoyvgvrroooyvvvgyrgoooyooogrrorvroyyvroyvogvyvyorovooyroyrogoooryryyrrogogrgorrgrovyoyovvvvygovovovvrogggvvovrogoyvvorooyyryvoyvvrgooyvvvygrvrggvrorogvvovoorvyyvoogrgoroorvoorgvyryorvgggvyyogogyooovgrvvoovyyrrryryyroovyryvryovrgrorvrvvogoovoryoyoyrvvoorgyogvvvgogyrrvgrrvoogyrgggorvoorovrvyovyroroyoygyoyroyovyyvogoyygryvorgroyyygryvryrgrygvggvggryyyoovvyovyyygyorvvyyyorvgrrvrvyrvooooryooooogogvyrgvvggyrogovorryvvoyoorrvryyyrooroooogrogryvvvgggr";

const WAYPOINT_PATTERN: &str = "roygbv";

// i think the calculation is current position - next postion index.
// if negative, flip to positive and add that value to total
// if positive, subtract positive from pattern length, add that value to total

// have to index by 1

fn calculate_travel_distance(current_position: usize, next_position: usize) -> usize {
    let waypoint_pattern_length: usize = WAYPOINT_PATTERN.len();
    let raw_distance: isize = current_position as isize - next_position as isize;
    if raw_distance == 0 {
        return waypoint_pattern_length;
    }
    if raw_distance < 0 {
        return (raw_distance * -1) as usize;
    } else {
        return waypoint_pattern_length - raw_distance as usize;
    }
}

fn calculate_longest_possible(waypoint_counts_map: HashMap<char, usize>) -> usize {
    let pattern: Vec<char> = WAYPOINT_PATTERN.chars().collect();
    let mut current_position: usize = 0;
    let mut total_cost: usize = 0;

    // reverse the string other than r, that provides the optimal order
    let color_order = iter::once(0).chain((1..pattern.len()).rev());

    for next_position in color_order {
        let color = pattern[next_position];
        let count = waypoint_counts_map.get(&color).copied().unwrap_or(0);

        if count == 0 {
            continue;
        }

        total_cost += calculate_travel_distance(current_position, next_position);
        total_cost += (count - 1) * pattern.len();
        current_position = next_position;
    }

    total_cost
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut current_position: usize = 0;
    let mut total_distance: usize = 0;

    let mut waypoint_counts_map: HashMap<char, usize> = HashMap::new();
    for c in PUZZLE_INPUT.chars() {
        *waypoint_counts_map.entry(c).or_insert(0) += 1;
        let next_position: usize = WAYPOINT_PATTERN.find(c).expect("not found") as usize;

        let travel_distance: usize = calculate_travel_distance(current_position, next_position);

        total_distance += travel_distance;

        current_position = next_position;
    }

    println!("{:?}", waypoint_counts_map);

    let longest_distance: usize = calculate_longest_possible(waypoint_counts_map);

    println!("{}", total_distance);
    println!("{}", longest_distance);

    Ok(())
}
