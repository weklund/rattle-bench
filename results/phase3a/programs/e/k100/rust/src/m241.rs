pub fn mix_241(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(258);
    acc = helper_241_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5097);
    acc = helper_241_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5098);
    acc = helper_241_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5099);
    acc = helper_241_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5100);
    acc = helper_241_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5101);
    acc = helper_241_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5102);
    acc = helper_241_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5103);
    acc = helper_241_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5104);
    acc = helper_241_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5105);
    acc = helper_241_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5106);
    acc = helper_241_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5107);
    acc = helper_241_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5108);
    acc = helper_241_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5109);
    acc = helper_241_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5110);
    acc = helper_241_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5111);
    acc = helper_241_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5112);
    acc = helper_241_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5113);
    acc = helper_241_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5114);
    acc = helper_241_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5115);
    acc = helper_241_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5116);
    acc = helper_241_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5117);
    acc = helper_241_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5118);
    acc = helper_241_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5119);
    acc = helper_241_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5120);
    acc = helper_241_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5121);
    acc = helper_241_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5122);
    acc = helper_241_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5123);
    acc = helper_241_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5124);
    acc = helper_241_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5125);
    acc = helper_241_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5126);
    acc = helper_241_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5127);
    acc = helper_241_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5128);
    acc = helper_241_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5129);
    acc = helper_241_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5130);
    acc = helper_241_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5131);
    acc = helper_241_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5132);
    acc
}

pub fn helper_241_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(241);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7471)
}

pub fn helper_241_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(242);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7472)
}

pub fn helper_241_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(243);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7473)
}

pub fn helper_241_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(244);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7474)
}

pub fn helper_241_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(245);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7475)
}

pub fn helper_241_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(246);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7476)
}

pub fn helper_241_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(247);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7477)
}

pub fn helper_241_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(248);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7478)
}

pub fn helper_241_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(249);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7479)
}

pub fn helper_241_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(250);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7480)
}

pub fn helper_241_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(251);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7481)
}

pub fn helper_241_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(252);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7482)
}

pub fn helper_241_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(253);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7483)
}

pub fn helper_241_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(254);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7484)
}

pub fn helper_241_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(255);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7485)
}

pub fn helper_241_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(256);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7486)
}

pub fn helper_241_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(257);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7487)
}

pub fn helper_241_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(258);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7488)
}

pub fn helper_241_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(259);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7489)
}

pub fn helper_241_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(260);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7490)
}

pub fn helper_241_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(261);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7491)
}

pub fn helper_241_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(262);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7492)
}

pub fn helper_241_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(263);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7493)
}

pub fn helper_241_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(264);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7494)
}

pub fn helper_241_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(265);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7495)
}

pub fn helper_241_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(266);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7496)
}

pub fn helper_241_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(267);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7497)
}

pub fn helper_241_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(268);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7498)
}

pub fn helper_241_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(269);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7499)
}

pub fn helper_241_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(270);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7500)
}

pub fn helper_241_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(271);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7501)
}

pub fn helper_241_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(272);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7502)
}

pub fn helper_241_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(273);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7503)
}

pub fn helper_241_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(274);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7504)
}

pub fn helper_241_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(275);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7505)
}

pub fn helper_241_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(276);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7506)
}
