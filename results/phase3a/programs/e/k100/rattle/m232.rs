pub fn mix_232(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(249);
    acc = helper_232_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4944);
    acc = helper_232_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4945);
    acc = helper_232_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4946);
    acc = helper_232_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4947);
    acc = helper_232_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4948);
    acc = helper_232_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4949);
    acc = helper_232_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4950);
    acc = helper_232_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4951);
    acc = helper_232_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4952);
    acc = helper_232_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4953);
    acc = helper_232_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4954);
    acc = helper_232_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4955);
    acc = helper_232_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4956);
    acc = helper_232_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4957);
    acc = helper_232_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4958);
    acc = helper_232_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4959);
    acc = helper_232_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4960);
    acc = helper_232_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4961);
    acc = helper_232_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4962);
    acc = helper_232_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4963);
    acc = helper_232_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4964);
    acc = helper_232_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4965);
    acc = helper_232_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4966);
    acc = helper_232_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4967);
    acc = helper_232_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4968);
    acc = helper_232_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4969);
    acc = helper_232_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4970);
    acc = helper_232_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4971);
    acc = helper_232_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4972);
    acc = helper_232_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4973);
    acc = helper_232_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4974);
    acc = helper_232_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4975);
    acc = helper_232_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4976);
    acc = helper_232_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4977);
    acc = helper_232_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4978);
    acc = helper_232_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4979);
    acc
}

pub fn helper_232_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(232);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7192)
}

pub fn helper_232_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(233);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7193)
}

pub fn helper_232_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(234);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7194)
}

pub fn helper_232_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(235);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7195)
}

pub fn helper_232_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(236);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7196)
}

pub fn helper_232_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(237);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7197)
}

pub fn helper_232_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(238);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7198)
}

pub fn helper_232_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(239);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7199)
}

pub fn helper_232_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(240);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7200)
}

pub fn helper_232_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(241);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7201)
}

pub fn helper_232_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(242);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7202)
}

pub fn helper_232_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(243);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7203)
}

pub fn helper_232_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(244);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7204)
}

pub fn helper_232_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(245);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7205)
}

pub fn helper_232_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(246);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7206)
}

pub fn helper_232_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(247);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7207)
}

pub fn helper_232_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(248);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7208)
}

pub fn helper_232_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(249);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7209)
}

pub fn helper_232_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(250);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7210)
}

pub fn helper_232_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(251);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7211)
}

pub fn helper_232_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(252);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7212)
}

pub fn helper_232_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(253);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7213)
}

pub fn helper_232_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(254);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7214)
}

pub fn helper_232_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(255);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7215)
}

pub fn helper_232_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(256);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7216)
}

pub fn helper_232_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(257);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7217)
}

pub fn helper_232_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(258);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7218)
}

pub fn helper_232_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(259);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7219)
}

pub fn helper_232_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(260);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7220)
}

pub fn helper_232_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(261);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7221)
}

pub fn helper_232_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(262);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7222)
}

pub fn helper_232_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(263);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7223)
}

pub fn helper_232_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(264);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7224)
}

pub fn helper_232_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(265);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7225)
}

pub fn helper_232_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(266);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7226)
}

pub fn helper_232_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(267);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7227)
}
