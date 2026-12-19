pub fn mix_148(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(165);
    acc = helper_148_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3516);
    acc = helper_148_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3517);
    acc = helper_148_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3518);
    acc = helper_148_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3519);
    acc = helper_148_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3520);
    acc = helper_148_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3521);
    acc = helper_148_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3522);
    acc = helper_148_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3523);
    acc = helper_148_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3524);
    acc = helper_148_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3525);
    acc = helper_148_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3526);
    acc = helper_148_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3527);
    acc = helper_148_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3528);
    acc = helper_148_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3529);
    acc = helper_148_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3530);
    acc = helper_148_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3531);
    acc = helper_148_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3532);
    acc = helper_148_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3533);
    acc = helper_148_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3534);
    acc = helper_148_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3535);
    acc = helper_148_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3536);
    acc = helper_148_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3537);
    acc = helper_148_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3538);
    acc = helper_148_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3539);
    acc = helper_148_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3540);
    acc = helper_148_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3541);
    acc = helper_148_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3542);
    acc = helper_148_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3543);
    acc = helper_148_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3544);
    acc = helper_148_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3545);
    acc = helper_148_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3546);
    acc = helper_148_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3547);
    acc = helper_148_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3548);
    acc = helper_148_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3549);
    acc = helper_148_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3550);
    acc = helper_148_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3551);
    acc
}

pub fn helper_148_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(148);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4588)
}

pub fn helper_148_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(149);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4589)
}

pub fn helper_148_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(150);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4590)
}

pub fn helper_148_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(151);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4591)
}

pub fn helper_148_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(152);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4592)
}

pub fn helper_148_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(153);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4593)
}

pub fn helper_148_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(154);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4594)
}

pub fn helper_148_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(155);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4595)
}

pub fn helper_148_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(156);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4596)
}

pub fn helper_148_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(157);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4597)
}

pub fn helper_148_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(158);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4598)
}

pub fn helper_148_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(159);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4599)
}

pub fn helper_148_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(160);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4600)
}

pub fn helper_148_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(161);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4601)
}

pub fn helper_148_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(162);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4602)
}

pub fn helper_148_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(163);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4603)
}

pub fn helper_148_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(164);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4604)
}

pub fn helper_148_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(165);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4605)
}

pub fn helper_148_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(166);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4606)
}

pub fn helper_148_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(167);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4607)
}

pub fn helper_148_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(168);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4608)
}

pub fn helper_148_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(169);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4609)
}

pub fn helper_148_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(170);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4610)
}

pub fn helper_148_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(171);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4611)
}

pub fn helper_148_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(172);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4612)
}

pub fn helper_148_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(173);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4613)
}

pub fn helper_148_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(174);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4614)
}

pub fn helper_148_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(175);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4615)
}

pub fn helper_148_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(176);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4616)
}

pub fn helper_148_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(177);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4617)
}

pub fn helper_148_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(178);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4618)
}

pub fn helper_148_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(179);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4619)
}

pub fn helper_148_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(180);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4620)
}

pub fn helper_148_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(181);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4621)
}

pub fn helper_148_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(182);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4622)
}

pub fn helper_148_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(183);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4623)
}
