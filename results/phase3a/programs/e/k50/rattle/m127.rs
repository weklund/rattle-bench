pub fn mix_127(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(144);
    acc = helper_127_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3159);
    acc = helper_127_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3160);
    acc = helper_127_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3161);
    acc = helper_127_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3162);
    acc = helper_127_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3163);
    acc = helper_127_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3164);
    acc = helper_127_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3165);
    acc = helper_127_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3166);
    acc = helper_127_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3167);
    acc = helper_127_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3168);
    acc = helper_127_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3169);
    acc = helper_127_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3170);
    acc = helper_127_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3171);
    acc = helper_127_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3172);
    acc = helper_127_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3173);
    acc = helper_127_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3174);
    acc = helper_127_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3175);
    acc = helper_127_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3176);
    acc = helper_127_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3177);
    acc = helper_127_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3178);
    acc = helper_127_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3179);
    acc = helper_127_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3180);
    acc = helper_127_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3181);
    acc = helper_127_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3182);
    acc = helper_127_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3183);
    acc = helper_127_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3184);
    acc = helper_127_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3185);
    acc = helper_127_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3186);
    acc = helper_127_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3187);
    acc = helper_127_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3188);
    acc = helper_127_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3189);
    acc = helper_127_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3190);
    acc = helper_127_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3191);
    acc = helper_127_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3192);
    acc = helper_127_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3193);
    acc = helper_127_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3194);
    acc
}

pub fn helper_127_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(127);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3937)
}

pub fn helper_127_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(128);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3938)
}

pub fn helper_127_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(129);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3939)
}

pub fn helper_127_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(130);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3940)
}

pub fn helper_127_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(131);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3941)
}

pub fn helper_127_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(132);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3942)
}

pub fn helper_127_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(133);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3943)
}

pub fn helper_127_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(134);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3944)
}

pub fn helper_127_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(135);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3945)
}

pub fn helper_127_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(136);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3946)
}

pub fn helper_127_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(137);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3947)
}

pub fn helper_127_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(138);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3948)
}

pub fn helper_127_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(139);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3949)
}

pub fn helper_127_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(140);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3950)
}

pub fn helper_127_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(141);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3951)
}

pub fn helper_127_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(142);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3952)
}

pub fn helper_127_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(143);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3953)
}

pub fn helper_127_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(144);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3954)
}

pub fn helper_127_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(145);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3955)
}

pub fn helper_127_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(146);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3956)
}

pub fn helper_127_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(147);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3957)
}

pub fn helper_127_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(148);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3958)
}

pub fn helper_127_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(149);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3959)
}

pub fn helper_127_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(150);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3960)
}

pub fn helper_127_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(151);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3961)
}

pub fn helper_127_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(152);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3962)
}

pub fn helper_127_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(153);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3963)
}

pub fn helper_127_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(154);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3964)
}

pub fn helper_127_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(155);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3965)
}

pub fn helper_127_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(156);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3966)
}

pub fn helper_127_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(157);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3967)
}

pub fn helper_127_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(158);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3968)
}

pub fn helper_127_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(159);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3969)
}

pub fn helper_127_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(160);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3970)
}

pub fn helper_127_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(161);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3971)
}

pub fn helper_127_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(162);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3972)
}
