use itertools::Itertools;

pub fn solve_1(barcodes: &str) -> usize {
    barcodes
        .lines()
        .map(Barcode::from)
        .map(|barcode| barcode.min_instruction_len())
        .sum()
}

pub fn solve_2(barcode: &str) -> usize {
    Barcode::from(barcode.lines().collect::<String>().as_str()).min_instruction_len()
}

#[derive(Debug, Clone)]
struct Barcode {
    colours: Vec<Colour>,
}

impl Barcode {
    fn min_instruction_len(&self) -> usize {
        (1..=self.colours.len())
            .find(|&instruction_len| self.is_valid(instruction_len))
            .expect("a minimum instruction length exists")
    }

    fn is_valid(&self, instruction_len: usize) -> bool {
        (0..instruction_len).all(|d_idx| {
            self.colours[d_idx..]
                .iter()
                .step_by(instruction_len)
                .filter(|&&colour| colour != Colour::Illegible)
                .all_equal()
        })
    }
}

impl From<&str> for Barcode {
    fn from(barcode: &str) -> Self {
        let colours = barcode.chars().map(Colour::from).collect();
        Self { colours }
    }
}

#[derive(Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash)]
enum Colour {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Illegible,
}

impl From<char> for Colour {
    fn from(colour: char) -> Self {
        match colour {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            '?' => Self::Illegible,
            _ => unreachable!(),
        }
    }
}

#[cfg(test)]
mod tests {
    use indoc::indoc;
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn day_04_part_01_sample() {
        let sample_1 = "rgbrgbrgbr";
        let sample_2 = "?rv";
        let sample_3 = "o??v???y";
        let sample_4 = "??bg?v??";
        let sample_5 = "??b?????";
        let sample_6 = "???";
        let sample_7 = indoc! {"
            rgbrgbrgbr
            ?rv
            o??v???y
            ??bg?v??
            ??b?????
            ???
        "};

        assert_eq!(3, solve_1(sample_1));
        assert_eq!(2, solve_1(sample_2));
        assert_eq!(5, solve_1(sample_3));
        assert_eq!(4, solve_1(sample_4));
        assert_eq!(1, solve_1(sample_5));
        assert_eq!(1, solve_1(sample_6));
        assert_eq!(16, solve_1(sample_7));
    }

    #[test]
    fn day_04_part_01_solution() {
        let input = include_str!("../../inputs/day_04.txt").trim();

        assert_eq!(7_995, solve_1(input));
    }

    #[test]
    fn day_04_part_02_sample() {
        let sample = indoc! {"
            rro??
            ?g
            ?g???
            ??r?????
            ??g?
            ??
            yy?v?o
            ???v
            b?g??
            ?y??v?or
            ????r?o
            ??
            ?????
            ?r??v?r
        "};

        assert_eq!(16, solve_2(sample));
    }

    #[test]
    fn day_04_part_02_solution() {
        let input = include_str!("../../inputs/day_04.txt").trim();

        assert_eq!(1_813, solve_2(input));
    }
}
