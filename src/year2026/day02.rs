// Day 02

type Input = Vec<u8>;

pub fn parse(input: &str) -> Input {
    input.trim().into()
}

const WAYPOINTS: &[u8; 6] = b"roygbv";

#[inline]
const fn waypoint_idx(b: u8) -> usize {
    match b {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!(),
    }
}

pub fn part_1(input: &Input) -> usize {
    let mut total_traveled = 0;
    let mut curr_pos = 0;

    for instruction in input.iter() {
        let mut distance = 1;
        while WAYPOINTS[(curr_pos + distance) % 6] != *instruction {
            distance += 1;
        }
        total_traveled += distance;
        curr_pos = (curr_pos + distance) % 6;
    }

    total_traveled
}

pub fn part_2(input: &Input) -> usize {
    let mut waypoints_counter: [usize; 6] = input.iter().fold([0; 6], |mut acc, &b| {
        acc[waypoint_idx(b)] += 1;
        acc
    });

    let mut distance_traveled = 0;
    let mut curr_pos = 0;
    loop {
        let best = WAYPOINTS
            .iter()
            .filter(|waypoint_b| waypoints_counter[waypoint_idx(**waypoint_b)] > 0)
            .map(|waypoint| {
                let mut distance = 1;
                while WAYPOINTS[(curr_pos + distance) % 6] != *waypoint {
                    distance += 1;
                }
                (distance, waypoint)
            })
            .max();

        if let Some((max_distance, waypoint)) = best {
            waypoints_counter[waypoint_idx(*waypoint)] -= 1;
            curr_pos = (curr_pos + max_distance) % 6;
            distance_traveled += max_distance;
        } else {
            break;
        }
    }

    distance_traveled
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "ooybrovvorvbvrvbobbybovorvyvvbbrrbboobovvvyvbvvvvvyovyoboboyoobobvovyrrybvvobvyvvobryovyvyooovyybvooyyobyorvvvvovoyvvbboyyoobrvrvobryrvooooyvroyoryvbbobbryvrbvbvvovroboyyyrbyoovrvvvyovbyvvobovbvbvrovorbrvyovovybyvvyovvbvrbbybvoovooobvyvbvoovroyvbvbrvvorbyovrbyvbyyvborrooboovyyyybyvvyovvovoorooyovvbbyyvyyvvrvbbvvbyyyryvyoyvvvvyvbvvyorrovvvyovovbyroobvryovvbbvovoobvrvvobbbroyvvooyrovyyvobbboovbovvyobvrovvbvbvbvovoborybybobvyboyryrovrovboovbvybvvbvovobvyyyovrvvboboyyvvrorbrbbrrovvyvyyroyrrvovrbvyvoooovyboovryvvoybrvvobbvobyoooobbbvrobvyyyvvvvyvvyybvoyoyovorooovovrvyvbvvvoyrooovbboyovryrvboyvvbrbvovbyyoyovvyvvyobvvyovyvvvvbvvyrovvobyvobrbvrvbyybbyvyvovyyyorvbovyyvbvoroyorbboyrobvroyovvyyrovvovorvvyvoyoovovvybobovrvvovorborvvryrbvvryyvvvrybybvoyvyovybyvyrboyyvrrbvvrovvorvrvybbbyvobbrovvvvvrvvbvrboyryryoovrovyooybyorrooorovyyvbvyobovyvovvoooyoyvvvvobvvvvvvobvyybbbyvyyyvoovvyyvbbrbybbvoyvrooobvorbooobrvvorbvbovroyvrvvbvvbvbrr";

    #[test]
    fn test_part_1() {
        let input = parse(EXAMPLE);
        assert_eq!(part_1(&input), 11);
        let input = parse("vbgyor");
        assert_eq!(part_1(&input), 30);
        let input = parse("vvvvvv");
        assert_eq!(part_1(&input), 35);
    }

    #[test]
    fn test_part_2() {
        let input = parse(EXAMPLE);
        assert_eq!(part_2(&input), 0);
    }
}
