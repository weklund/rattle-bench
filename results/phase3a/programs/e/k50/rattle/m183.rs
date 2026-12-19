pub fn mix_183(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(200);
    acc = helper_183_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4111);
    acc = helper_183_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4112);
    acc = helper_183_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4113);
    acc = helper_183_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4114);
    acc = helper_183_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4115);
    acc = helper_183_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4116);
    acc = helper_183_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4117);
    acc = helper_183_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4118);
    acc = helper_183_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4119);
    acc = helper_183_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4120);
    acc = helper_183_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4121);
    acc = helper_183_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4122);
    acc = helper_183_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4123);
    acc = helper_183_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4124);
    acc = helper_183_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4125);
    acc = helper_183_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4126);
    acc = helper_183_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4127);
    acc = helper_183_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4128);
    acc = helper_183_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4129);
    acc = helper_183_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4130);
    acc = helper_183_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4131);
    acc = helper_183_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4132);
    acc = helper_183_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4133);
    acc = helper_183_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4134);
    acc = helper_183_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4135);
    acc = helper_183_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4136);
    acc = helper_183_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4137);
    acc = helper_183_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4138);
    acc = helper_183_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4139);
    acc = helper_183_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4140);
    acc = helper_183_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4141);
    acc = helper_183_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4142);
    acc = helper_183_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4143);
    acc = helper_183_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4144);
    acc = helper_183_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4145);
    acc = helper_183_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4146);
    acc
}

pub fn helper_183_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(183);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5673)
}

pub fn helper_183_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(184);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5674)
}

pub fn helper_183_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(185);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5675)
}

pub fn helper_183_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(186);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5676)
}

pub fn helper_183_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(187);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5677)
}

pub fn helper_183_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(188);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5678)
}

pub fn helper_183_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(189);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5679)
}

pub fn helper_183_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(190);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5680)
}

pub fn helper_183_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(191);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5681)
}

pub fn helper_183_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(192);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5682)
}

pub fn helper_183_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(193);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5683)
}

pub fn helper_183_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(194);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5684)
}

pub fn helper_183_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(195);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5685)
}

pub fn helper_183_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(196);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5686)
}

pub fn helper_183_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(197);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5687)
}

pub fn helper_183_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(198);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5688)
}

pub fn helper_183_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(199);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5689)
}

pub fn helper_183_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(200);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5690)
}

pub fn helper_183_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(201);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5691)
}

pub fn helper_183_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(202);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5692)
}

pub fn helper_183_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(203);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5693)
}

pub fn helper_183_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(204);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5694)
}

pub fn helper_183_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(205);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5695)
}

pub fn helper_183_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(206);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5696)
}

pub fn helper_183_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(207);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5697)
}

pub fn helper_183_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(208);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5698)
}

pub fn helper_183_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(209);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5699)
}

pub fn helper_183_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(210);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5700)
}

pub fn helper_183_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(211);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5701)
}

pub fn helper_183_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(212);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5702)
}

pub fn helper_183_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(213);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5703)
}

pub fn helper_183_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(214);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5704)
}

pub fn helper_183_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(215);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5705)
}

pub fn helper_183_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(216);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5706)
}

pub fn helper_183_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(217);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5707)
}

pub fn helper_183_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(218);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5708)
}
