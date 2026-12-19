pub fn mix_160(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(177);
    acc = helper_160_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3720);
    acc = helper_160_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3721);
    acc = helper_160_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3722);
    acc = helper_160_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3723);
    acc = helper_160_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3724);
    acc = helper_160_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3725);
    acc = helper_160_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3726);
    acc = helper_160_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3727);
    acc = helper_160_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3728);
    acc = helper_160_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3729);
    acc = helper_160_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3730);
    acc = helper_160_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3731);
    acc = helper_160_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3732);
    acc = helper_160_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3733);
    acc = helper_160_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3734);
    acc = helper_160_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3735);
    acc = helper_160_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3736);
    acc = helper_160_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3737);
    acc = helper_160_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3738);
    acc = helper_160_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3739);
    acc = helper_160_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3740);
    acc = helper_160_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3741);
    acc = helper_160_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3742);
    acc = helper_160_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3743);
    acc = helper_160_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3744);
    acc = helper_160_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3745);
    acc = helper_160_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3746);
    acc = helper_160_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3747);
    acc = helper_160_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3748);
    acc = helper_160_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3749);
    acc = helper_160_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3750);
    acc = helper_160_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3751);
    acc = helper_160_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3752);
    acc = helper_160_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3753);
    acc = helper_160_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3754);
    acc = helper_160_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3755);
    acc
}

pub fn helper_160_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(160);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4960)
}

pub fn helper_160_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(161);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4961)
}

pub fn helper_160_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(162);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4962)
}

pub fn helper_160_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(163);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4963)
}

pub fn helper_160_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(164);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4964)
}

pub fn helper_160_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(165);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4965)
}

pub fn helper_160_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(166);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4966)
}

pub fn helper_160_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(167);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4967)
}

pub fn helper_160_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(168);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4968)
}

pub fn helper_160_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(169);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4969)
}

pub fn helper_160_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(170);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4970)
}

pub fn helper_160_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(171);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4971)
}

pub fn helper_160_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(172);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4972)
}

pub fn helper_160_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(173);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4973)
}

pub fn helper_160_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(174);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4974)
}

pub fn helper_160_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(175);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4975)
}

pub fn helper_160_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(176);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4976)
}

pub fn helper_160_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(177);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4977)
}

pub fn helper_160_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(178);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4978)
}

pub fn helper_160_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(179);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4979)
}

pub fn helper_160_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(180);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4980)
}

pub fn helper_160_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(181);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4981)
}

pub fn helper_160_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(182);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4982)
}

pub fn helper_160_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(183);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4983)
}

pub fn helper_160_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(184);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4984)
}

pub fn helper_160_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(185);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4985)
}

pub fn helper_160_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(186);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4986)
}

pub fn helper_160_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(187);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4987)
}

pub fn helper_160_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(188);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4988)
}

pub fn helper_160_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(189);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4989)
}

pub fn helper_160_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(190);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4990)
}

pub fn helper_160_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(191);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4991)
}

pub fn helper_160_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(192);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4992)
}

pub fn helper_160_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(193);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4993)
}

pub fn helper_160_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(194);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4994)
}

pub fn helper_160_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(195);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4995)
}
