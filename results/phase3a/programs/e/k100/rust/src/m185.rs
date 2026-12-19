pub fn mix_185(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(202);
    acc = helper_185_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4145);
    acc = helper_185_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4146);
    acc = helper_185_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4147);
    acc = helper_185_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4148);
    acc = helper_185_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4149);
    acc = helper_185_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4150);
    acc = helper_185_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4151);
    acc = helper_185_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4152);
    acc = helper_185_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4153);
    acc = helper_185_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4154);
    acc = helper_185_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4155);
    acc = helper_185_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4156);
    acc = helper_185_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4157);
    acc = helper_185_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4158);
    acc = helper_185_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4159);
    acc = helper_185_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4160);
    acc = helper_185_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4161);
    acc = helper_185_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4162);
    acc = helper_185_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4163);
    acc = helper_185_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4164);
    acc = helper_185_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4165);
    acc = helper_185_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4166);
    acc = helper_185_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4167);
    acc = helper_185_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4168);
    acc = helper_185_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4169);
    acc = helper_185_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4170);
    acc = helper_185_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4171);
    acc = helper_185_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4172);
    acc = helper_185_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4173);
    acc = helper_185_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4174);
    acc = helper_185_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4175);
    acc = helper_185_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4176);
    acc = helper_185_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4177);
    acc = helper_185_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4178);
    acc = helper_185_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4179);
    acc = helper_185_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4180);
    acc
}

pub fn helper_185_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(185);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5735)
}

pub fn helper_185_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(186);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5736)
}

pub fn helper_185_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(187);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5737)
}

pub fn helper_185_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(188);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5738)
}

pub fn helper_185_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(189);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5739)
}

pub fn helper_185_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(190);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5740)
}

pub fn helper_185_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(191);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5741)
}

pub fn helper_185_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(192);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5742)
}

pub fn helper_185_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(193);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5743)
}

pub fn helper_185_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(194);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5744)
}

pub fn helper_185_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(195);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5745)
}

pub fn helper_185_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(196);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5746)
}

pub fn helper_185_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(197);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5747)
}

pub fn helper_185_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(198);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5748)
}

pub fn helper_185_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(199);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5749)
}

pub fn helper_185_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(200);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5750)
}

pub fn helper_185_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(201);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5751)
}

pub fn helper_185_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(202);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5752)
}

pub fn helper_185_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(203);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5753)
}

pub fn helper_185_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(204);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5754)
}

pub fn helper_185_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(205);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5755)
}

pub fn helper_185_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(206);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5756)
}

pub fn helper_185_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(207);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5757)
}

pub fn helper_185_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(208);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5758)
}

pub fn helper_185_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(209);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5759)
}

pub fn helper_185_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(210);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5760)
}

pub fn helper_185_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(211);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5761)
}

pub fn helper_185_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(212);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5762)
}

pub fn helper_185_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(213);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5763)
}

pub fn helper_185_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(214);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5764)
}

pub fn helper_185_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(215);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5765)
}

pub fn helper_185_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(216);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5766)
}

pub fn helper_185_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(217);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5767)
}

pub fn helper_185_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(218);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5768)
}

pub fn helper_185_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(219);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5769)
}

pub fn helper_185_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(220);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5770)
}
