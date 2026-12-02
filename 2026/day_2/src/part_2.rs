pub fn solve(input: &str) -> u32 {
    let mut waypoints = parse_input(input);

    let mut sum = 0;
    let mut curr = 1;

    loop {
        if waypoints.is_empty() {
            break;
        }

        waypoints.sort_unstable_by_key(|&next_point| compare_pos(curr, next_point));

        let next = waypoints.pop().unwrap();

        sum += compare_pos(curr, next) as u32;

        curr = next;
    }

    sum
}

fn compare_pos(curr: u8, next: u8) -> u8 {
    if next > curr {
        next - curr
    } else {
        6 - curr + next
    }
}

fn parse_input(input: &str) -> Vec<u8> {
    input
        .trim()
        .chars()
        .map(|p| match p {
            'r' => 1,
            'o' => 2,
            'y' => 3,
            'g' => 4,
            'b' => 5,
            'v' => 6,
            e => panic!("invalid color: {e}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let expected = 33;
        let actual = solve("vrvbvg");

        assert_eq!(expected, actual);
    }

    #[test]
    fn test_2() {
        let expected = 55;
        let actual = solve("groovyyoyo");

        assert_eq!(expected, actual);
    }

    #[test]
    fn test_3() {
        let expected = 103;
        let actual = solve("roygbvroygbvroygbv");

        assert_eq!(expected, actual);
    }
}
