

pub fn play(data:Vec<&str>){
    let possible_colours = ["b", "w", "black", "white"];
let possible_coordinates = [
    "a", "b", "c", "d", "e", "f", "g", "h", "j",
    "k", "l", "m", "n", "o", "p", "q", "r", "s", "t",
];

if data.len() < 3 {
    println!("? invalid color or coordinate");
    return;
}

let colour_owned = data[1].to_lowercase();
let colour = colour_owned.as_str();
if !possible_colours.contains(&colour) {
    println!("? invalid color or coordinate");
    return;
}

let coord_lower = data[2].to_lowercase();
if coord_lower == "pass" || coord_lower == "resign" {
    // обработка паса или сдачи
    return;
}

let first_coord_owned: String = coord_lower
    .chars()
    .next()
    .map(|c| c.to_string())
    .unwrap_or_default();
let first_coordinate = first_coord_owned.as_str();

if !possible_coordinates.contains(&first_coordinate) {
    println!("? invalid color or coordinate");
    return;
}
}