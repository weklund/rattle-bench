pub fn mix_187(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(204);
    acc = helper_187_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4179);
    acc = helper_187_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4180);
    acc = helper_187_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4181);
    acc = helper_187_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4182);
    acc = helper_187_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4183);
    acc = helper_187_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4184);
    acc = helper_187_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4185);
    acc = helper_187_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4186);
    acc = helper_187_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4187);
    acc = helper_187_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4188);
    acc = helper_187_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4189);
    acc = helper_187_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4190);
    acc = helper_187_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4191);
    acc = helper_187_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4192);
    acc = helper_187_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4193);
    acc = helper_187_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4194);
    acc = helper_187_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4195);
    acc = helper_187_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4196);
    acc = helper_187_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4197);
    acc = helper_187_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4198);
    acc = helper_187_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4199);
    acc = helper_187_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4200);
    acc = helper_187_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4201);
    acc = helper_187_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4202);
    acc = helper_187_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4203);
    acc = helper_187_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4204);
    acc = helper_187_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4205);
    acc = helper_187_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4206);
    acc = helper_187_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4207);
    acc = helper_187_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4208);
    acc = helper_187_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4209);
    acc = helper_187_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4210);
    acc = helper_187_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4211);
    acc = helper_187_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4212);
    acc = helper_187_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4213);
    acc = helper_187_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4214);
    acc
}

pub fn helper_187_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(187);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5797)
}

pub fn helper_187_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(188);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5798)
}

pub fn helper_187_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(189);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5799)
}

pub fn helper_187_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(190);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5800)
}

pub fn helper_187_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(191);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5801)
}

pub fn helper_187_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(192);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5802)
}

pub fn helper_187_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(193);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5803)
}

pub fn helper_187_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(194);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5804)
}

pub fn helper_187_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(195);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5805)
}

pub fn helper_187_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(196);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5806)
}

pub fn helper_187_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(197);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5807)
}

pub fn helper_187_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(198);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5808)
}

pub fn helper_187_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(199);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5809)
}

pub fn helper_187_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(200);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5810)
}

pub fn helper_187_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(201);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5811)
}

pub fn helper_187_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(202);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5812)
}

pub fn helper_187_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(203);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5813)
}

pub fn helper_187_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(204);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5814)
}

pub fn helper_187_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(205);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5815)
}

pub fn helper_187_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(206);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5816)
}

pub fn helper_187_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(207);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5817)
}

pub fn helper_187_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(208);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5818)
}

pub fn helper_187_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(209);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5819)
}

pub fn helper_187_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(210);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5820)
}

pub fn helper_187_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(211);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5821)
}

pub fn helper_187_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(212);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5822)
}

pub fn helper_187_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(213);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5823)
}

pub fn helper_187_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(214);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5824)
}

pub fn helper_187_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(215);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5825)
}

pub fn helper_187_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(216);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5826)
}

pub fn helper_187_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(217);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5827)
}

pub fn helper_187_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(218);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5828)
}

pub fn helper_187_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(219);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5829)
}

pub fn helper_187_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(220);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5830)
}

pub fn helper_187_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(221);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5831)
}

pub fn helper_187_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(222);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5832)
}
