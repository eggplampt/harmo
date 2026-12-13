use harmo::engine::key::hooks::OptionalMembers;

fn members(held: u32, sounded: u32) -> OptionalMembers {
    OptionalMembers { shared: 1, held, sounded, fixed: 0 }
}

#[test]
fn a_hearing_may_hold_a_member_that_has_sounded() {
    assert!(members(0b10, 0b10).differs_only_in_sounded(&members(0, 0), false));
}

#[test]
fn a_hearing_may_not_hold_a_member_that_has_not_sounded() {
    assert!(!members(0b10, 0).differs_only_in_sounded(&members(0, 0), false));
}

#[test]
fn a_hearing_may_not_leave_out_a_member_the_best_holds() {
    assert!(!members(0b10, 0b10).differs_only_in_sounded(&members(0b11, 0b11), false));
}

#[test]
fn a_hearing_may_leave_out_a_member_that_does_not_sound_plainly_where_omissions_are_kept() {
    assert!(members(0, 0).differs_only_in_sounded(&members(0b1, 0b1), true));
}

#[test]
fn a_hearing_may_not_leave_out_a_member_that_sounds_plainly() {
    let best = OptionalMembers { fixed: 0b1, ..members(0b1, 0b1) };
    assert!(!members(0, 0).differs_only_in_sounded(&best, true));
}

#[test]
fn a_hearing_that_shares_nothing_with_the_best_is_not_kept() {
    let other = OptionalMembers { shared: 2, ..members(0b1, 0b1) };
    assert!(!other.differs_only_in_sounded(&members(0, 0), false));
}
