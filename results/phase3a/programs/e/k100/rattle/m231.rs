pub fn mix_231(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(248);
    acc = helper_231_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4927);
    acc = helper_231_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4928);
    acc = helper_231_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4929);
    acc = helper_231_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4930);
    acc = helper_231_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4931);
    acc = helper_231_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4932);
    acc = helper_231_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4933);
    acc = helper_231_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4934);
    acc = helper_231_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4935);
    acc = helper_231_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4936);
    acc = helper_231_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4937);
    acc = helper_231_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4938);
    acc = helper_231_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4939);
    acc = helper_231_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4940);
    acc = helper_231_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4941);
    acc = helper_231_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4942);
    acc = helper_231_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4943);
    acc = helper_231_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4944);
    acc = helper_231_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4945);
    acc = helper_231_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4946);
    acc = helper_231_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4947);
    acc = helper_231_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4948);
    acc = helper_231_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4949);
    acc = helper_231_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4950);
    acc = helper_231_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4951);
    acc = helper_231_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4952);
    acc = helper_231_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4953);
    acc = helper_231_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4954);
    acc = helper_231_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4955);
    acc = helper_231_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4956);
    acc = helper_231_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4957);
    acc = helper_231_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4958);
    acc = helper_231_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4959);
    acc = helper_231_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4960);
    acc = helper_231_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4961);
    acc = helper_231_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4962);
    acc
}

pub fn helper_231_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(231);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7161)
}

pub fn helper_231_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(232);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7162)
}

pub fn helper_231_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(233);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7163)
}

pub fn helper_231_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(234);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7164)
}

pub fn helper_231_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(235);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7165)
}

pub fn helper_231_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(236);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7166)
}

pub fn helper_231_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(237);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7167)
}

pub fn helper_231_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(238);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7168)
}

pub fn helper_231_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(239);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7169)
}

pub fn helper_231_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(240);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7170)
}

pub fn helper_231_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(241);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7171)
}

pub fn helper_231_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(242);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7172)
}

pub fn helper_231_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(243);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7173)
}

pub fn helper_231_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(244);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7174)
}

pub fn helper_231_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(245);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7175)
}

pub fn helper_231_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(246);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7176)
}

pub fn helper_231_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(247);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7177)
}

pub fn helper_231_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(248);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7178)
}

pub fn helper_231_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(249);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7179)
}

pub fn helper_231_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(250);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7180)
}

pub fn helper_231_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(251);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7181)
}

pub fn helper_231_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(252);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7182)
}

pub fn helper_231_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(253);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7183)
}

pub fn helper_231_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(254);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7184)
}

pub fn helper_231_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(255);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7185)
}

pub fn helper_231_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(256);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7186)
}

pub fn helper_231_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(257);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7187)
}

pub fn helper_231_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(258);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7188)
}

pub fn helper_231_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(259);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7189)
}

pub fn helper_231_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(260);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7190)
}

pub fn helper_231_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(261);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7191)
}

pub fn helper_231_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(262);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7192)
}

pub fn helper_231_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(263);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7193)
}

pub fn helper_231_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(264);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7194)
}

pub fn helper_231_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(265);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7195)
}

pub fn helper_231_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(266);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7196)
}
