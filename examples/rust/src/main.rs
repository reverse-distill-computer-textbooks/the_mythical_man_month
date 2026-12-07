//! A bounded toy model, not a model calibrated to real project schedules.
#[derive(Clone, Copy)]
struct Job {
    a: u32,
    b: u32,
    review: u32,
    training: u32,
    serial: bool,
}

fn finish(j: Job, hire: bool) -> u64 {
    let (a, b, r, t) = (u64::from(j.a), u64::from(j.b),
                       u64::from(j.review), u64::from(j.training));
    match (hire, j.serial) {
        (false, _) => a + b + r,
        (true, true) => t + a + b + r,
        (true, false) => t + a.max(b) + r,
    }
}

fn day_oracle(mut j: Job, hire: bool) -> u64 {
    let mut day = 0;
    while (hire && j.training != 0) || j.a != 0 || j.b != 0 || j.review != 0 {
        if hire && j.training != 0 {
            j.training -= 1;
        } else if j.a != 0 || j.b != 0 {
            if j.a == 0 || (hire && !j.serial) {
                j.b = j.b.saturating_sub(1);
            }
            j.a = j.a.saturating_sub(1);
        } else {
            j.review -= 1;
        }
        day += 1;
    }
    day
}

fn verify() {
    use std::cmp::Ordering::*;
    let (mut cases, mut helped, mut tied, mut hurt) = (0, 0, 0, 0);
    for a in 0..7 {
        for b in 0..7 {
            for review in 0..4 {
                for training in 0..7 {
                    for serial in [false, true] {
                        let j = Job { a, b, review, training, serial };
                        let solo = finish(j, false);
                        let added = finish(j, true);
                        assert_eq!(solo, day_oracle(j, false));
                        assert_eq!(added, day_oracle(j, true));
                        cases += 2;
                        match added.cmp(&solo) {
                            Less => helped += 1,
                            Equal => tied += 1,
                            Greater => hurt += 1,
                        }
                    }
                }
            }
        }
    }
    assert_eq!(cases, 5488);
    let independent = Job { a: 6, b: 4, review: 2, training: 1, serial: false };
    let serial = Job { serial: true, ..independent };
    assert_eq!((finish(independent,true), finish(serial,true), finish(serial,false)), (9,13,12));
    println!("{cases} schedule checks; hire helped {helped}, tied {tied}, hurt {hurt}");
}

fn main() {
    verify();
}

#[test]
fn enumeration() {
    verify();
}
