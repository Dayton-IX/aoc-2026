use std::{isize, usize};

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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut current_position: usize = 0;
    let mut total_distance: usize = 0;

    for c in PUZZLE_INPUT.chars() {
        let next_position: usize = WAYPOINT_PATTERN.find(c).expect("not found") as usize;

        let travel_distance: usize = calculate_travel_distance(current_position, next_position);

        total_distance += travel_distance;

        current_position = next_position;
    }

    print!("{}", total_distance);

    Ok(())
}
