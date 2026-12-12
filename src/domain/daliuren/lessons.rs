//! Four lessons and the nine methods of selecting the three transmissions.
use super::{BRANCH_ELEMENT, BRANCHES, Plate, STEMS, horse, overcomes};

const SEAT: [usize; 10] = [2, 4, 5, 7, 5, 7, 8, 10, 11, 1];
const PUNISH: [usize; 12] = [3, 10, 5, 0, 4, 8, 6, 1, 2, 9, 7, 11];

#[derive(Clone, Copy)]
pub(super) struct Lesson {
    pub lower: &'static str,
    pub upper: usize,
    lower_element: usize,
}

impl Lesson {
    pub fn control(self) -> &'static str {
        let upper = BRANCH_ELEMENT[self.upper];
        if overcomes(self.lower_element, upper) {
            "下贼上"
        } else if overcomes(upper, self.lower_element) {
            "上克下"
        } else {
            ""
        }
    }
}

pub(super) struct Lessons<'a> {
    plate: &'a Plate,
    pub four: [Lesson; 4],
}

pub(super) type ResultSet = (&'static str, [usize; 3]);

impl<'a> Lessons<'a> {
    pub fn new(plate: &'a Plate) -> Self {
        let s = plate.day % 10;
        let b = plate.day % 12;
        let gan = plate.above(SEAT[s]);
        let branch = |base: usize| Lesson {
            upper: plate.above(base),
            lower: BRANCHES[base],
            lower_element: BRANCH_ELEMENT[base],
        };
        Self {
            plate,
            four: [
                Lesson {
                    upper: gan,
                    lower: STEMS[s],
                    lower_element: s / 2,
                },
                branch(gan),
                branch(b),
                branch(plate.above(b)),
            ],
        }
    }

    // Count both branches and their lodged stems along the path back to
    // the upper spirit's own house. The direction of 克 follows the lesson.
    fn depth(&self, upper: usize, thief: bool) -> usize {
        let mut pos = self.plate.below(upper);
        let applies = |e| {
            if thief {
                overcomes(e, BRANCH_ELEMENT[upper])
            } else {
                overcomes(BRANCH_ELEMENT[upper], e)
            }
        };
        let mut score = 0;
        while pos != upper {
            score += usize::from(applies(BRANCH_ELEMENT[pos]));
            for (s, &seat) in SEAT.iter().enumerate() {
                if pos == seat && applies(s / 2) {
                    score += 1
                }
            }
            pos = (pos + 1) % 12;
        }
        score
    }

    fn direct(&self) -> Option<(&'static str, usize)> {
        for (control, label, thief) in [
            ("下贼上", "贼克·重审课", true),
            ("上克下", "贼克·元首课", false),
        ] {
            let mut candidates = Vec::new();
            for lesson in self.four {
                if lesson.control() == control && !candidates.contains(&lesson.upper) {
                    candidates.push(lesson.upper)
                }
            }
            if candidates.is_empty() {
                continue;
            }
            if candidates.len() == 1 {
                return Some((label, candidates[0]));
            }
            let same = |&b: &usize| b % 2 == self.plate.day % 2;
            if candidates.iter().any(same) {
                candidates.retain(same)
            }
            if candidates.len() == 1 {
                return Some(("比用·知一课", candidates[0]));
            }
            // 孟、仲、季 are determined on the earth plate. Preserve
            // lesson order on a tie, giving priority to 干上.
            let winner = candidates.into_iter().enumerate().max_by_key(|&(i, u)| {
                let rank = [1, 0, 2][self.plate.below(u) % 3];
                (self.depth(u, thief), rank, std::cmp::Reverse(i))
            })?;
            return Some(("涉害课", winner.1));
        }
        None
    }

    fn chain(&self, label: &'static str, first: usize) -> ResultSet {
        let second = self.plate.above(first);
        (label, [first, second, self.plate.above(second)])
    }

    pub fn transmissions(&self) -> ResultSet {
        let p = self.plate;
        let (s, b) = (p.day % 10, p.day % 12);
        let yang = s.is_multiple_of(2);
        let [gan, _, zhi, yin] = self.four.map(|l| l.upper);
        let direct = self.direct();
        if p.shift == 0 {
            let first = direct.map_or(if yang { gan } else { zhi }, |(_, u)| u);
            // 自刑 switches to the other upper spirit. On 乙 days direct
            // control selects 干上 even though the day stem is yin.
            let second = if PUNISH[first] == first {
                if first == gan { zhi } else { gan }
            } else {
                PUNISH[first]
            };
            // 六壬大全 · 伏吟课 uses the opposite of the middle spirit
            // for both a second self-punishment and the 卯 → 子 → 卯 loop.
            let next = PUNISH[second];
            let last = if next == second || next == first {
                (second + 6) % 12
            } else {
                next
            };
            return ("伏吟课", [first, second, last]);
        }
        if p.shift == 6 {
            return if let Some((_, first)) = direct {
                self.chain("反吟·有克", first)
            } else {
                ("反吟·无依格", [horse(b), zhi, gan])
            };
        }
        if let Some((label, u)) = direct {
            return self.chain(label, u);
        }
        // 八专 skips remote control, but never takes priority over 贼克.
        if SEAT[s] == b {
            let first = if yang {
                (gan + 2) % 12
            } else {
                (yin + 10) % 12
            };
            return ("八专课", [first, gan, gan]);
        }
        let mut distinct = Vec::new();
        for l in self.four {
            if !distinct.contains(&l.upper) {
                distinct.push(l.upper)
            }
        }
        for (remote, label) in [(true, "遥克·蒿矢课"), (false, "遥克·弹射课")] {
            let mut matching = distinct.iter().copied().filter(|&u| {
                let e = BRANCH_ELEMENT[u];
                if remote {
                    overcomes(e, s / 2)
                } else {
                    overcomes(s / 2, e)
                }
            });
            if let Some(first) = matching.next() {
                let chosen = if first % 2 == s % 2 {
                    first
                } else {
                    matching.find(|u| u % 2 == s % 2).unwrap_or(first)
                };
                return self.chain(label, chosen);
            }
        }
        if distinct.len() == 3 {
            let first = if yang {
                p.above(SEAT[(s + 5) % 10])
            } else {
                (b + 4) % 12
            };
            ("别责课", [first, gan, gan])
        } else if yang {
            ("昴星·阳日", [p.above(9), zhi, gan])
        } else {
            ("昴星·阴日", [p.below(9), gan, zhi])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_sixty_days_by_twelve_rotations() {
        let mut methods = std::collections::BTreeSet::new();
        for day in 0..60 {
            for shift in 0..12 {
                let plate = Plate::new(day, shift, 0, true);
                let lessons = Lessons::new(&plate);
                let (rule, [first, middle, last]) = lessons.transmissions();
                assert!(first < 12 && middle < 12 && last < 12);
                let method = rule.get(..6).expect("two-character name");
                methods.insert(method);
                let [gan, _, zhi, _] = lessons.four.map(|l| l.upper);
                match method {
                    "伏吟" => assert_eq!(shift, 0),
                    "反吟" => {
                        assert_eq!(shift, 6);
                        if lessons.direct().is_some() {
                            assert_eq!([middle, last], [(first + 6) % 12, first]);
                        } else {
                            assert_eq!([first, middle, last], [horse(day), zhi, gan])
                        }
                    }
                    "别责" | "八专" => {
                        assert!(lessons.direct().is_none());
                        assert_eq!([middle, last], [gan, gan]);
                        assert_eq!(method == "八专", SEAT[day % 10] == day % 12);
                    }
                    "昴星" => {
                        if day % 2 == 0 {
                            assert_eq!([first, middle, last], [plate.above(9), zhi, gan])
                        } else {
                            assert_eq!([first, middle, last], [plate.below(9), gan, zhi])
                        }
                    }
                    _ => {
                        assert_eq!(middle, plate.above(first));
                        assert_eq!(last, plate.above(middle));
                        if method == "比用" {
                            assert_eq!(first % 2, day % 2)
                        }
                        if method == "遥克" {
                            assert!(lessons.direct().is_none())
                        }
                    }
                }
            }
        }
        assert_eq!(
            methods,
            [
                "贼克", "比用", "涉害", "遥克", "昴星", "别责", "八专", "伏吟", "反吟"
            ]
            .into_iter()
            .collect()
        );
    }
}
