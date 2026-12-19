pub fn mix_182(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(199);
    acc = helper_182_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4094);
    acc = helper_182_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4095);
    acc = helper_182_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4096);
    acc = helper_182_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4097);
    acc = helper_182_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4098);
    acc = helper_182_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4099);
    acc = helper_182_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4100);
    acc = helper_182_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4101);
    acc = helper_182_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4102);
    acc = helper_182_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4103);
    acc = helper_182_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4104);
    acc = helper_182_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4105);
    acc = helper_182_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4106);
    acc = helper_182_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4107);
    acc = helper_182_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4108);
    acc = helper_182_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4109);
    acc = helper_182_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4110);
    acc = helper_182_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4111);
    acc = helper_182_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4112);
    acc = helper_182_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4113);
    acc = helper_182_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4114);
    acc = helper_182_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4115);
    acc = helper_182_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4116);
    acc = helper_182_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4117);
    acc = helper_182_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4118);
    acc = helper_182_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4119);
    acc = helper_182_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4120);
    acc = helper_182_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4121);
    acc = helper_182_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4122);
    acc = helper_182_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4123);
    acc = helper_182_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4124);
    acc = helper_182_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4125);
    acc = helper_182_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4126);
    acc = helper_182_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4127);
    acc = helper_182_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4128);
    acc = helper_182_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4129);
    acc
}

pub fn helper_182_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(182);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5642)
}

pub fn helper_182_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(183);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5643)
}

pub fn helper_182_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(184);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5644)
}

pub fn helper_182_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(185);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5645)
}

pub fn helper_182_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(186);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5646)
}

pub fn helper_182_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(187);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5647)
}

pub fn helper_182_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(188);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5648)
}

pub fn helper_182_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(189);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5649)
}

pub fn helper_182_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(190);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5650)
}

pub fn helper_182_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(191);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5651)
}

pub fn helper_182_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(192);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5652)
}

pub fn helper_182_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(193);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5653)
}

pub fn helper_182_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(194);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5654)
}

pub fn helper_182_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(195);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5655)
}

pub fn helper_182_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(196);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5656)
}

pub fn helper_182_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(197);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5657)
}

pub fn helper_182_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(198);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5658)
}

pub fn helper_182_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(199);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5659)
}

pub fn helper_182_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(200);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5660)
}

pub fn helper_182_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(201);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5661)
}

pub fn helper_182_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(202);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5662)
}

pub fn helper_182_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(203);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5663)
}

pub fn helper_182_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(204);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5664)
}

pub fn helper_182_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(205);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5665)
}

pub fn helper_182_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(206);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5666)
}

pub fn helper_182_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(207);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5667)
}

pub fn helper_182_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(208);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5668)
}

pub fn helper_182_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(209);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5669)
}

pub fn helper_182_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(210);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5670)
}

pub fn helper_182_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(211);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5671)
}

pub fn helper_182_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(212);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5672)
}

pub fn helper_182_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(213);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5673)
}

pub fn helper_182_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(214);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5674)
}

pub fn helper_182_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(215);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5675)
}

pub fn helper_182_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(216);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5676)
}

pub fn helper_182_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(217);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5677)
}
