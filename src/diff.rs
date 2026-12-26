#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Both,
    Old,
    New,
}

pub fn lines<'a>(old: &'a str, new: &'a str) -> Vec<(Side, &'a str)> {
    let (old, new): (Vec<&str>, Vec<&str>) = (old.lines().collect(), new.lines().collect());
    let mut common = vec![vec![0_u32; new.len() + 1]; old.len() + 1];
    for i in (0..old.len()).rev() {
        for j in (0..new.len()).rev() {
            common[i][j] =
                if old[i] == new[j] { common[i + 1][j + 1] + 1 } else { common[i + 1][j].max(common[i][j + 1]) };
        }
    }
    let (mut i, mut j) = (0, 0);
    let mut found = Vec::new();
    while i < old.len() || j < new.len() {
        let (side, line) = if i < old.len() && j < new.len() && old[i] == new[j] {
            (Side::Both, old[i])
        } else if j == new.len() || (i < old.len() && common[i + 1][j] >= common[i][j + 1]) {
            (Side::Old, old[i])
        } else {
            (Side::New, new[j])
        };
        i += usize::from(side != Side::New);
        j += usize::from(side != Side::Old);
        found.push((side, line));
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_is_on_its_side() {
        let found = lines("a\nb\nc", "a\nx\nc\nd");
        assert_eq!(found, [(Side::Both, "a"), (Side::Old, "b"), (Side::New, "x"), (Side::Both, "c"), (Side::New, "d")]);
        assert!(lines("", "").is_empty());
    }

    #[test]
    fn both_texts_can_be_put_together_again() {
        let (old, new) = ("one\ntwo\nthree\ntwo", "two\nthree\nfour\ntwo\none");
        let found = lines(old, new);
        let side = |other: Side| -> String {
            let kept = found.iter().filter(|(side, _)| *side != other).map(|(_, line)| *line);
            kept.collect::<Vec<_>>().join("\n")
        };
        assert_eq!((side(Side::New).as_str(), side(Side::Old).as_str()), (old, new));
    }
}
