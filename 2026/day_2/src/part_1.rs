pub fn solve(input: &str) -> u32 {
    let waypoints = parse_input(input);

    let mut sum = 0;
    let mut curr = 1;

    for next_point in waypoints {
        if next_point > curr {
            sum += (next_point - curr) as u32;
        } else {
            sum += (6 - curr + next_point) as u32;
        }

        curr = next_point;
    }

    sum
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
        let expected = 11;
        let actual = solve("roygbv");

        assert_eq!(expected, actual);
    }

    #[test]
    fn test_2() {
        let expected = 30;
        let actual = solve("vbgyor");

        assert_eq!(expected, actual);
    }

    #[test]
    fn test_3() {
        let expected = 35;
        let actual = solve("vvvvvv");

        assert_eq!(expected, actual);
    }
}
