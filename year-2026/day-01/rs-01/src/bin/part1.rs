use rs_2026_01::*;

fn main() {
    let input = rs_2026_01::static_read("input1.txt");
    let mut input_ids = rs_2026_01::parse(&input);
    input_ids.sort();
    let mut frequency = input_ids
        .into_iter()
        .fold(Vec::<(usize, usize)>::new(), |mut acc, x| {
            if let Some(last) = acc.last_mut() {
                if last.0 == x {
                    last.1 += 1;
                    return acc;
                }
            }
            acc.push((x, 1));
            acc
        });
    frequency.sort_by_key(|e| e.1);
    let answer: usize = frequency[frequency.len() - 3..]
        .iter()
        .map(|e| e.0)
        .product();
    println!("{:?}", &frequency[frequency.len() - 3..]);
    println!("{}", answer);
}

#[cfg(test)]
mod test {

    use super::*;

    #[test]
    fn first_test() {
        let input = rs_2026_01::static_read("example1.txt");
        let mut input_ids = rs_2026_01::parse(&input);
        input_ids.sort();
        let mut frequency =
            input_ids
                .into_iter()
                .fold(Vec::<(usize, usize)>::new(), |mut acc, x| {
                    if let Some(last) = acc.last_mut() {
                        if last.0 == x {
                            last.1 += 1;
                            return acc;
                        }
                    }
                    acc.push((x, 1));
                    acc
                });
        frequency.sort_by_key(|e| e.1);
        let answer: usize = frequency[frequency.len() - 3..]
            .iter()
            .map(|e| e.0)
            .product();
        println!("{:?}", &frequency[frequency.len() - 3..]);
        assert_eq!(answer, 186276);
        println!("{}", answer);
    }
}
