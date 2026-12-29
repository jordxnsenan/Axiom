"""compares Axiom's stored rational values and error cases with fractions.Fraction"""

import operator
import subprocess
from collections import Counter
from fractions import Fraction
from itertools import product
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]

MIN_I64 = -(2**63)
MAX_I64 = 2**63 - 1

OPERATIONS = (
    operator.add,
    operator.sub,
    operator.mul,
    operator.truediv,
)

# generates deterministic mathematical inputs
def generate_cases():
    boundaries = (
        MIN_I64,
        MIN_I64 + 1,
        MAX_I64 - 1,
        MAX_I64,
    )

    components = (*range(-100, 101), *boundaries)

    yield from product(components, repeat=2)

    numerators = (
        *boundaries,
        -123, -7, -2, -1, 0, 1, 2, 3, 7, 123,
    )

    denominators = (
        1, 2, 3, 4, 7, 12, 23,
        2**61, 2**62,
        MAX_I64 - 1, MAX_I64,
    )

    operands = list(product(numerators, denominators))

    for left, right in product(operands, repeat=2):
        yield left + right

# applies Axioms numerical storage constraints
def stored_value(value):
    # fraction reduces first so only the final components need a range check
    if not MIN_I64 <= value.numerator <= MAX_I64 or value.denominator > MAX_I64:
        return "overflow"

    return f"{value.numerator}/{value.denominator}"

# calculates independent reference answers
def expected_results(case):
    if len(case) == 2:
        numerator, denominator = case

        if denominator == 0:
            return ["zero_denominator"]

        return [stored_value(Fraction(numerator, denominator))]

    a, b, c, d = case

    left = Fraction(a, b)
    right = Fraction(c, d)

    results = []

    for operation in OPERATIONS:
        try:
            results.append(stored_value(operation(left, right)))
        except ZeroDivisionError:
            results.append("division_by_zero")

    return results


def main():
    cases = list(generate_cases())

    inputs = "".join(
        " ".join(map(str, case)) + "\n"
        for case in cases
    )

    process = subprocess.run(
        [
            "cargo", "run", "--quiet", "--locked",
            "-p", "axiom-expression",
            "--example", "rational_results",
        ],
        cwd=ROOT,
        input=inputs,
        stdout=subprocess.PIPE,
        text=True,
        check=True,
    )

    rows = process.stdout.splitlines()

    if len(rows) != len(cases):
        raise SystemExit(
            f"Expected {len(cases)} rows, received {len(rows)}"
        )

    counts = Counter()

    for case, row in zip(cases, rows):
        expected = expected_results(case)
        actual = row.split()

        if len(actual) != len(expected):
            raise SystemExit(
                f"Input {case}: expected {len(expected)} results, got {row!r}"
            )

        for index, value in enumerate(expected):
            if actual[index] != value:
                operation = "new"

                if len(case) == 4:
                    operation = OPERATIONS[index].__name__

                raise SystemExit(
                    f"{operation}{case}: expected {value}, "
                    f"received {actual[index]}"
                )

            if "/" in value:
                counts["exact"] += 1
            else:
                counts[value] += 1

    print(f"Passed {sum(counts.values()):,} comparisons")

    for outcome, count in sorted(counts.items()):
        print(f"{outcome}: {count:,}")


if __name__ == "__main__":
    main()