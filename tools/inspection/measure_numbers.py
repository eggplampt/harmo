"""Restores measure numbers that a score file writes out of sequence by mistake, as harmo's reader does.

Some chorale files number a few bars, usually the two halves of a bar split by a repeat sign, from some
other count ("185", "186" in place of 8 and 9), while the numbering around them runs on as if they had
been numbered in sequence. Numbering that restarts, skips, or carries a suffix ("12a", "X1") stays.
"""

import re


def restore_stray_numbers(numbers):
    """Returns the measure numbers with each stray run put back in sequence."""
    numbers = list(numbers)
    index = 1
    while index < len(numbers):
        run = stray_run(numbers, index)
        if run is None:
            index += 1
            continue
        end, shift = run
        numbers[index:end] = [str(int(number) + shift) for number in numbers[index:end]]
        index = end
    return numbers


def stray_run(numbers, start):
    """Returns the end of the stray run starting at `start` and how far to move its numbers, or None.
    A run is stray when its first number jumps more than one ahead of the measure before, its numbers go up
    by at most one at a time, and the measure after it continues from the run moved back."""
    before, first = leading_number(numbers[start - 1]), plain_number(numbers[start])
    if before is None or first is None or first <= before + 1:
        return None
    last, end = first, start + 1
    while end < len(numbers) and plain_number(numbers[end]) in (last, last + 1):
        last, end = plain_number(numbers[end]), end + 1
    shift = before + 1 - first
    after = leading_number(numbers[end]) if end < len(numbers) else None
    return (end, shift) if after == last + shift + 1 else None


def plain_number(number):
    return int(number) if number.isdigit() else None


def leading_number(number):
    match = re.match(r"\d+", number)
    return int(match.group()) if match else None
