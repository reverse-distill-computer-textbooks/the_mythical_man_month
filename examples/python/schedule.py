"""Toy schedule: two work packets and one mandatory integration review."""
from itertools import product

def finish(a: int, b: int, review: int, training: int,
           hire: bool, serial: bool) -> int:
    """All quantities are nonnegative integer days at the decision point."""
    if not hire:
        return a + b + review
    return training + (a + b if serial else max(a, b)) + review

def day_oracle(a: int, b: int, review: int, training: int,
               hire: bool, serial: bool) -> int:
    day = 0
    while (hire and training) or a or b or review:
        # A day acts on only one phase. Completing implementation never
        # allows integration on the same day.
        if hire and training:
            training -= 1
        elif a or b:
            use_second_lane = hire and not serial
            if b and (not a or use_second_lane):
                b -= 1
            if a:
                a -= 1
        else:
            review -= 1
        day += 1
    return day

def verify() -> None:
    cases = equal = helped = hurt = 0
    for a, b, review, training, serial in product(
            range(7), range(7), range(4), range(7), (False, True)):
        solo = finish(a, b, review, training, False, serial)
        added = finish(a, b, review, training, True, serial)
        assert solo == day_oracle(a, b, review, training, False, serial)
        assert added == day_oracle(a, b, review, training, True, serial)
        cases += 2
        helped += added < solo
        equal += added == solo
        hurt += added > solo
    print(f"{cases} schedule checks; hire helped {helped}, tied {equal}, hurt {hurt}")
    assert finish(6, 4, 2, 1, True, False) == 9
    assert finish(6, 4, 2, 1, True, True) == 13
    assert finish(6, 4, 2, 1, False, True) == 12

if __name__ == "__main__":
    verify()
