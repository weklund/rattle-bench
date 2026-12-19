pub fn mix_240(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(257);
    acc = helper_240_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5080);
    acc = helper_240_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5081);
    acc = helper_240_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5082);
    acc = helper_240_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5083);
    acc = helper_240_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5084);
    acc = helper_240_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5085);
    acc = helper_240_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5086);
    acc = helper_240_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5087);
    acc = helper_240_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5088);
    acc = helper_240_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5089);
    acc = helper_240_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5090);
    acc = helper_240_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5091);
    acc = helper_240_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5092);
    acc = helper_240_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5093);
    acc = helper_240_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5094);
    acc = helper_240_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5095);
    acc = helper_240_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5096);
    acc = helper_240_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5097);
    acc = helper_240_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5098);
    acc = helper_240_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5099);
    acc = helper_240_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5100);
    acc = helper_240_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5101);
    acc = helper_240_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5102);
    acc = helper_240_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5103);
    acc = helper_240_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5104);
    acc = helper_240_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5105);
    acc = helper_240_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5106);
    acc = helper_240_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5107);
    acc = helper_240_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5108);
    acc = helper_240_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5109);
    acc = helper_240_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5110);
    acc = helper_240_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5111);
    acc = helper_240_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5112);
    acc = helper_240_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5113);
    acc = helper_240_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5114);
    acc = helper_240_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5115);
    acc
}

pub fn helper_240_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(240);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7440)
}

pub fn helper_240_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(241);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7441)
}

pub fn helper_240_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(242);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7442)
}

pub fn helper_240_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(243);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7443)
}

pub fn helper_240_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(244);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7444)
}

pub fn helper_240_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(245);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7445)
}

pub fn helper_240_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(246);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7446)
}

pub fn helper_240_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(247);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7447)
}

pub fn helper_240_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(248);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7448)
}

pub fn helper_240_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(249);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7449)
}

pub fn helper_240_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(250);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7450)
}

pub fn helper_240_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(251);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7451)
}

pub fn helper_240_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(252);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7452)
}

pub fn helper_240_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(253);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7453)
}

pub fn helper_240_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(254);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7454)
}

pub fn helper_240_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(255);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7455)
}

pub fn helper_240_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(256);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7456)
}

pub fn helper_240_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(257);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7457)
}

pub fn helper_240_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(258);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7458)
}

pub fn helper_240_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(259);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7459)
}

pub fn helper_240_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(260);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7460)
}

pub fn helper_240_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(261);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7461)
}

pub fn helper_240_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(262);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7462)
}

pub fn helper_240_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(263);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7463)
}

pub fn helper_240_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(264);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7464)
}

pub fn helper_240_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(265);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7465)
}

pub fn helper_240_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(266);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7466)
}

pub fn helper_240_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(267);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7467)
}

pub fn helper_240_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(268);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7468)
}

pub fn helper_240_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(269);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7469)
}

pub fn helper_240_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(270);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7470)
}

pub fn helper_240_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(271);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7471)
}

pub fn helper_240_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(272);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7472)
}

pub fn helper_240_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(273);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7473)
}

pub fn helper_240_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(274);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7474)
}

pub fn helper_240_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(275);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7475)
}
