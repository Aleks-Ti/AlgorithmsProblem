const INPUT: &str = "vyovgovvvvoyggryoorvgovggoovovvyrvyoooyvorygogorooovrygyvovyvyvyroyovyoyvyorggyygyryoryyvgoooyoovyygvvorvvovgrvrvyoyroogooyyvygyvrvvgvvyvvyvvvvyroyvrooyyvoooogoyrogvrrrryryyyoygvvyoryvvvvoroyooygyogvvoyrvgryyoooryvyyvvvyogovyovovrrrvoyvogovgoovvgvrroooovyyvryyyvvgyogvrovygyyrvrvgvoyovgvvovrgoooooyyoooyvvovvyryoovoyvgvgrgvrvyorrvovogvrrovyooovyyyyorgygroyggrovgvyyoovoyooorgoryvryvyyvrgygyoyyyogryygoyoyoyoyovogyoyvyyoovvogyrovygooyooyrvvyoyoyvogvorvyrvvvgovryrvvgyryooooyovoyoyvyvoygvrygoovvryyrovvyoyyygvvoyvyygvrygrrvyvvoryoyovvvoygvrogovoovgvvvrrygvvooryrvovrvorvoyvovvgvvrryvyryoygvoryvyyvyvyyygyogvogvyyggyryyvvovoorgrryyvoyryvvvrgyrovooyrvovooygvooyvyvyyvgvvorvyvrgvoorroyyryvygorvyrooygvrvrorrvrvoyyorovyoyyyvyvogvvrygvvrvgyvrgoyvorvvovoyorroorgovyovvyyvooyoroyovvyoogyyoyryygyvvvooyyoovyrgggggvgryyvvvvoovyvoryggvyvrvovygrvvvovyoyyroyoovovyoogvroyyovyovvyyoyogyvyrvyvroovovoyooyyvvyrvorvyyyovovvoorvoryyrorgyorogryyovyvyyryvvgogoooooovorvoyyvgyoyoyvvgyoyoyygvyyogrgvryvovyyvygooorryyvyyroygoo";
const MAP: &str = "roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv";

fn find_robot_steps(input_command: &str, robot_map: &str) -> usize {
    let chars: Vec<char> = robot_map.chars().collect();
    let mut right: usize = 0;
    let mut step: usize = 0;
    let map_len = chars.len();
    for cmd in input_command.chars() {
        right += 1;
        step += 1;

        if right == map_len {
            right = 0;
        }

        while chars[right] != cmd {
            right += 1;
            step += 1;
            if right == map_len {
                right = 0
            }
        }
    }
    step
}

fn main() {
    let steps = find_robot_steps(INPUT, MAP);
    println!("? {steps}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_robot_steps() {
        let input_1 = "roygbv";
        let input_2 = "vbgyor";
        let input_3 = "vvvvvv";
        let steps_1 = find_robot_steps(input_1, MAP);
        assert!(steps_1 == 11);
        let steps_1 = find_robot_steps(input_2, MAP);
        assert!(steps_1 == 30);
        let steps_1 = find_robot_steps(input_3, MAP);
        assert!(steps_1 == 35);
    }
}
