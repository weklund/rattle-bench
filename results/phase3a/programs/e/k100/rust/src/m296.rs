pub fn mix_296(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(313);
    acc = helper_296_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6032);
    acc = helper_296_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6033);
    acc = helper_296_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6034);
    acc = helper_296_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6035);
    acc = helper_296_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6036);
    acc = helper_296_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6037);
    acc = helper_296_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6038);
    acc = helper_296_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6039);
    acc = helper_296_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6040);
    acc = helper_296_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6041);
    acc = helper_296_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6042);
    acc = helper_296_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6043);
    acc = helper_296_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6044);
    acc = helper_296_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6045);
    acc = helper_296_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6046);
    acc = helper_296_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6047);
    acc = helper_296_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6048);
    acc = helper_296_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6049);
    acc = helper_296_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6050);
    acc = helper_296_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6051);
    acc = helper_296_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6052);
    acc = helper_296_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6053);
    acc = helper_296_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6054);
    acc = helper_296_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6055);
    acc = helper_296_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6056);
    acc = helper_296_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6057);
    acc = helper_296_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6058);
    acc = helper_296_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6059);
    acc = helper_296_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6060);
    acc = helper_296_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6061);
    acc = helper_296_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6062);
    acc = helper_296_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6063);
    acc = helper_296_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6064);
    acc = helper_296_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6065);
    acc = helper_296_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6066);
    acc = helper_296_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6067);
    acc
}

pub fn helper_296_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(296);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9176)
}

pub fn helper_296_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(297);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9177)
}

pub fn helper_296_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(298);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9178)
}

pub fn helper_296_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(299);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9179)
}

pub fn helper_296_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(300);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9180)
}

pub fn helper_296_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(301);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9181)
}

pub fn helper_296_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(302);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9182)
}

pub fn helper_296_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(303);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9183)
}

pub fn helper_296_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(304);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9184)
}

pub fn helper_296_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(305);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9185)
}

pub fn helper_296_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(306);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9186)
}

pub fn helper_296_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(307);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9187)
}

pub fn helper_296_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(308);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9188)
}

pub fn helper_296_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(309);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9189)
}

pub fn helper_296_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(310);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9190)
}

pub fn helper_296_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(311);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9191)
}

pub fn helper_296_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(312);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9192)
}

pub fn helper_296_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(313);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9193)
}

pub fn helper_296_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(314);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9194)
}

pub fn helper_296_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(315);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9195)
}

pub fn helper_296_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(316);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9196)
}

pub fn helper_296_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(317);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9197)
}

pub fn helper_296_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(318);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9198)
}

pub fn helper_296_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(319);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9199)
}

pub fn helper_296_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(320);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9200)
}

pub fn helper_296_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(321);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9201)
}

pub fn helper_296_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(322);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9202)
}

pub fn helper_296_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(323);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9203)
}

pub fn helper_296_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(324);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9204)
}

pub fn helper_296_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(325);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9205)
}

pub fn helper_296_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(326);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9206)
}

pub fn helper_296_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(327);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9207)
}

pub fn helper_296_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(328);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9208)
}

pub fn helper_296_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(329);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9209)
}

pub fn helper_296_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(330);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9210)
}

pub fn helper_296_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(331);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9211)
}
