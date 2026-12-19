pub fn mix_153(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(170);
    acc = helper_153_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3601);
    acc = helper_153_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3602);
    acc = helper_153_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3603);
    acc = helper_153_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3604);
    acc = helper_153_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3605);
    acc = helper_153_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3606);
    acc = helper_153_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3607);
    acc = helper_153_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3608);
    acc = helper_153_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3609);
    acc = helper_153_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3610);
    acc = helper_153_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3611);
    acc = helper_153_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3612);
    acc = helper_153_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3613);
    acc = helper_153_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3614);
    acc = helper_153_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3615);
    acc = helper_153_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3616);
    acc = helper_153_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3617);
    acc = helper_153_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3618);
    acc = helper_153_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3619);
    acc = helper_153_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3620);
    acc = helper_153_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3621);
    acc = helper_153_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3622);
    acc = helper_153_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3623);
    acc = helper_153_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3624);
    acc = helper_153_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3625);
    acc = helper_153_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3626);
    acc = helper_153_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3627);
    acc = helper_153_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3628);
    acc = helper_153_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3629);
    acc = helper_153_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3630);
    acc = helper_153_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3631);
    acc = helper_153_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3632);
    acc = helper_153_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3633);
    acc = helper_153_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3634);
    acc = helper_153_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3635);
    acc = helper_153_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3636);
    acc
}

pub fn helper_153_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(153);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4743)
}

pub fn helper_153_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(154);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4744)
}

pub fn helper_153_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(155);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4745)
}

pub fn helper_153_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(156);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4746)
}

pub fn helper_153_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(157);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4747)
}

pub fn helper_153_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(158);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4748)
}

pub fn helper_153_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(159);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4749)
}

pub fn helper_153_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(160);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4750)
}

pub fn helper_153_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(161);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4751)
}

pub fn helper_153_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(162);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4752)
}

pub fn helper_153_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(163);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4753)
}

pub fn helper_153_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(164);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4754)
}

pub fn helper_153_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(165);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4755)
}

pub fn helper_153_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(166);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4756)
}

pub fn helper_153_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(167);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4757)
}

pub fn helper_153_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(168);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4758)
}

pub fn helper_153_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(169);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4759)
}

pub fn helper_153_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(170);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4760)
}

pub fn helper_153_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(171);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4761)
}

pub fn helper_153_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(172);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4762)
}

pub fn helper_153_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(173);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4763)
}

pub fn helper_153_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(174);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4764)
}

pub fn helper_153_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(175);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4765)
}

pub fn helper_153_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(176);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4766)
}

pub fn helper_153_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(177);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4767)
}

pub fn helper_153_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(178);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4768)
}

pub fn helper_153_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(179);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4769)
}

pub fn helper_153_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(180);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4770)
}

pub fn helper_153_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(181);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4771)
}

pub fn helper_153_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(182);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4772)
}

pub fn helper_153_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(183);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4773)
}

pub fn helper_153_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(184);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4774)
}

pub fn helper_153_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(185);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4775)
}

pub fn helper_153_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(186);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4776)
}

pub fn helper_153_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(187);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4777)
}

pub fn helper_153_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(188);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4778)
}
