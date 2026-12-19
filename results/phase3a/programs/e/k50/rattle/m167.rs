pub fn mix_167(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(184);
    acc = helper_167_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3839);
    acc = helper_167_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3840);
    acc = helper_167_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3841);
    acc = helper_167_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3842);
    acc = helper_167_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3843);
    acc = helper_167_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3844);
    acc = helper_167_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3845);
    acc = helper_167_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3846);
    acc = helper_167_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3847);
    acc = helper_167_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3848);
    acc = helper_167_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3849);
    acc = helper_167_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3850);
    acc = helper_167_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3851);
    acc = helper_167_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3852);
    acc = helper_167_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3853);
    acc = helper_167_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3854);
    acc = helper_167_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3855);
    acc = helper_167_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3856);
    acc = helper_167_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3857);
    acc = helper_167_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3858);
    acc = helper_167_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3859);
    acc = helper_167_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3860);
    acc = helper_167_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3861);
    acc = helper_167_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3862);
    acc = helper_167_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3863);
    acc = helper_167_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3864);
    acc = helper_167_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3865);
    acc = helper_167_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3866);
    acc = helper_167_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3867);
    acc = helper_167_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3868);
    acc = helper_167_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3869);
    acc = helper_167_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3870);
    acc = helper_167_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3871);
    acc = helper_167_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3872);
    acc = helper_167_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3873);
    acc = helper_167_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3874);
    acc
}

pub fn helper_167_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(167);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5177)
}

pub fn helper_167_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(168);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5178)
}

pub fn helper_167_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(169);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5179)
}

pub fn helper_167_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(170);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5180)
}

pub fn helper_167_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(171);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5181)
}

pub fn helper_167_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(172);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5182)
}

pub fn helper_167_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(173);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5183)
}

pub fn helper_167_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(174);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5184)
}

pub fn helper_167_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(175);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5185)
}

pub fn helper_167_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(176);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5186)
}

pub fn helper_167_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(177);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5187)
}

pub fn helper_167_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(178);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5188)
}

pub fn helper_167_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(179);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5189)
}

pub fn helper_167_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(180);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5190)
}

pub fn helper_167_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(181);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5191)
}

pub fn helper_167_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(182);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5192)
}

pub fn helper_167_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(183);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5193)
}

pub fn helper_167_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(184);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5194)
}

pub fn helper_167_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(185);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5195)
}

pub fn helper_167_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(186);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5196)
}

pub fn helper_167_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(187);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5197)
}

pub fn helper_167_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(188);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5198)
}

pub fn helper_167_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(189);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5199)
}

pub fn helper_167_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(190);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5200)
}

pub fn helper_167_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(191);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5201)
}

pub fn helper_167_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(192);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5202)
}

pub fn helper_167_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(193);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5203)
}

pub fn helper_167_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(194);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5204)
}

pub fn helper_167_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(195);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5205)
}

pub fn helper_167_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(196);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5206)
}

pub fn helper_167_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(197);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5207)
}

pub fn helper_167_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(198);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5208)
}

pub fn helper_167_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(199);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5209)
}

pub fn helper_167_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(200);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5210)
}

pub fn helper_167_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(201);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5211)
}

pub fn helper_167_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(202);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5212)
}
