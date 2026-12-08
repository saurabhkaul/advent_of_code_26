use std::collections::HashMap;

pub fn run() {
    let pattern = HashMap::from([
        (
            'r',
            HashMap::from([('r', 6), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]),
        ),
        (
            'o',
            HashMap::from([('r', 5), ('o', 6), ('y', 1), ('g', 2), ('b', 3), ('v', 4)]),
        ),
        (
            'y',
            HashMap::from([('r', 4), ('o', 5), ('y', 6), ('g', 1), ('b', 2), ('v', 3)]),
        ),
        (
            'g',
            HashMap::from([('r', 3), ('o', 4), ('y', 5), ('g', 6), ('b', 1), ('v', 2)]),
        ),
        (
            'b',
            HashMap::from([('r', 2), ('o', 3), ('y', 4), ('g', 5), ('b', 6), ('v', 1)]),
        ),
        (
            'v',
            HashMap::from([('r', 1), ('o', 2), ('y', 3), ('g', 4), ('b', 5), ('v', 6)]),
        ),
    ]);

    //adding the starting waypoint 'r'
    let input = 'r'.to_string() + &input();

    let ans_1 = get_distance_for_str(&input, &pattern);
    println!("ans 1 : {ans_1}");

    let mut freq_map = HashMap::new();
    for c in input.chars() {
        *freq_map.entry(c).or_insert(0) += 1;
    }

    let longest = get_longest_from_map(freq_map);
    let distance = get_distance_for_str(&longest, &pattern);

    println!("ans 2 : {distance}");
}

fn get_distance_for_str(input: &String, pattern: &HashMap<char, HashMap<char, u32>>) -> u32 {
    let distance = |from, to| pattern.get(&from).unwrap().get(&to).unwrap();

    input
        .chars()
        .zip(input.chars().skip(1))
        .fold(0, |acc, (c, next_c)| acc + distance(c, next_c))
}

fn get_longest_from_map(mut freq_map: HashMap<char, u32>) -> String {
    let mut base_path = ['r', 'v', 'b', 'g', 'y', 'o'];

    let mut out = String::new();
    let mut current_waypoint = 'r';

    let rotate = |base_path: &mut [char; 6], waypoint: &char| {
        let pos = base_path.iter().position(|c| c == waypoint).unwrap();
        base_path.rotate_right(pos)
    };

    let create_str_and_remove_key_freq_map =
        |freq_map: &mut HashMap<char, u32>, waypoint: &char| -> Option<String> {
            if let Some(freq) = freq_map.get(waypoint) {
                let out = waypoint.to_string().repeat(*freq as usize);
                freq_map.remove(waypoint);
                Some(out)
            } else {
                None
            }
        };

    while !freq_map.is_empty() {
        rotate(&mut base_path, &current_waypoint);
        match create_str_and_remove_key_freq_map(&mut freq_map, &current_waypoint) {
            Some(s) => out.push_str(&s),
            None => {
                let pos = base_path
                    .iter()
                    .position(|c| *c == current_waypoint)
                    .unwrap();
                current_waypoint = base_path[pos + 1]
            }
        }
    }

    out
}

fn input() -> String {
    "ooboyyvrobrvrbyrbovvorvvryyovvvbyroyooorbvrvvvyobbbbvoobyooyoyvovovbovyrbyrbyoyvroooboobooovovyoorooryovbvyorrvyrvyybbbyboyvvooovybrbyobbybovvrvvroyvbyrryvvyboyyyvyobvrooorryroyrbovrorrorvovobvooyvobyoryyrboyvbyrvyvbvrbybvovoyyyvoorroryrrvvoyryvoyyryvbyvrvobyobbvbovrvroyyoovvvboyoyvvorobvyoobyoyovovbovrbrbyyvvvvbovbbvrrbovvyovyoorrobbvvvryrvvoooooobovvrrvyboobyobrbvrrvrbovryrvborybyvyroovvvrovbybyryoyooorroybyooyyvoyoroooovyvvybvrobvobyvbvoybbboyvbbboybrvryrybooyryrvobrryybvobvyobobvovbbvbvoyovryvooybvbooboovyrroovoyybyyvvyrovobyoobovrbvyoorovbooboroybyvrbbyrobyybyrbobvvooobovbooobrbovorvyrbrbbvooovyyooovvrbrovybvoyvroryborovoroovbbvvobrrybvrobvvrrrobvoobvobovvroyrobvbovoovoyrovoboovyoovrybobrrooyovvrboryrooyyvyrobbovvboorvvrrooyyrvryvbbvbrroyryyyoovyoyyvvboyoybobyvrooyvvoyobooybybvbvoovbbrvyyorybobrvvoyvbrrybvbyobroyvrooyybbrvvbrovyybyvbovoovvbrbyvroovryrbbrbybyyorvoyryrbrorvvyyyrvryvboyoyyyoyvvvbvrvorboooyyvrbrbybyvbovoyryyvorrybvvbovobvbrvyrvoryryyvoovbvyoorrrbbryvvvrovobrvbvrorvbbobyryorvvryvvryoovvbrbvrorbrroyorrbvyvoyrrobrbbobyybboobyoovyvoobrbovyyyrroovyoyrvbr".to_string()
}
