pub fn mix_147(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(164);
    acc = helper_147_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3499);
    acc = helper_147_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3500);
    acc = helper_147_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3501);
    acc = helper_147_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3502);
    acc = helper_147_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3503);
    acc = helper_147_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3504);
    acc = helper_147_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3505);
    acc = helper_147_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3506);
    acc = helper_147_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3507);
    acc = helper_147_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3508);
    acc = helper_147_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3509);
    acc = helper_147_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3510);
    acc = helper_147_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3511);
    acc = helper_147_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3512);
    acc = helper_147_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3513);
    acc = helper_147_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3514);
    acc = helper_147_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3515);
    acc = helper_147_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3516);
    acc = helper_147_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3517);
    acc = helper_147_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3518);
    acc = helper_147_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3519);
    acc = helper_147_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3520);
    acc = helper_147_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3521);
    acc = helper_147_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3522);
    acc = helper_147_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3523);
    acc = helper_147_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3524);
    acc = helper_147_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3525);
    acc = helper_147_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3526);
    acc = helper_147_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3527);
    acc = helper_147_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3528);
    acc = helper_147_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3529);
    acc = helper_147_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3530);
    acc = helper_147_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3531);
    acc = helper_147_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3532);
    acc = helper_147_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3533);
    acc = helper_147_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3534);
    acc
}

pub fn helper_147_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(147);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4557)
}

pub fn helper_147_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(148);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4558)
}

pub fn helper_147_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(149);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4559)
}

pub fn helper_147_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(150);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4560)
}

pub fn helper_147_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(151);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4561)
}

pub fn helper_147_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(152);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4562)
}

pub fn helper_147_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(153);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4563)
}

pub fn helper_147_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(154);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4564)
}

pub fn helper_147_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(155);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4565)
}

pub fn helper_147_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(156);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4566)
}

pub fn helper_147_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(157);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4567)
}

pub fn helper_147_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(158);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4568)
}

pub fn helper_147_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(159);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4569)
}

pub fn helper_147_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(160);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4570)
}

pub fn helper_147_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(161);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4571)
}

pub fn helper_147_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(162);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4572)
}

pub fn helper_147_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(163);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4573)
}

pub fn helper_147_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(164);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4574)
}

pub fn helper_147_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(165);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4575)
}

pub fn helper_147_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(166);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4576)
}

pub fn helper_147_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(167);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4577)
}

pub fn helper_147_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(168);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4578)
}

pub fn helper_147_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(169);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4579)
}

pub fn helper_147_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(170);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4580)
}

pub fn helper_147_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(171);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4581)
}

pub fn helper_147_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(172);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4582)
}

pub fn helper_147_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(173);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4583)
}

pub fn helper_147_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(174);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4584)
}

pub fn helper_147_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(175);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4585)
}

pub fn helper_147_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(176);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4586)
}

pub fn helper_147_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(177);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4587)
}

pub fn helper_147_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(178);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4588)
}

pub fn helper_147_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(179);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4589)
}

pub fn helper_147_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(180);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4590)
}

pub fn helper_147_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(181);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4591)
}

pub fn helper_147_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(182);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4592)
}
