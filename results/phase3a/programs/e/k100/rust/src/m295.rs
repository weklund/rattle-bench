pub fn mix_295(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(312);
    acc = helper_295_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6015);
    acc = helper_295_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6016);
    acc = helper_295_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6017);
    acc = helper_295_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6018);
    acc = helper_295_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6019);
    acc = helper_295_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6020);
    acc = helper_295_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6021);
    acc = helper_295_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6022);
    acc = helper_295_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6023);
    acc = helper_295_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6024);
    acc = helper_295_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6025);
    acc = helper_295_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6026);
    acc = helper_295_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6027);
    acc = helper_295_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6028);
    acc = helper_295_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6029);
    acc = helper_295_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6030);
    acc = helper_295_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6031);
    acc = helper_295_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6032);
    acc = helper_295_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6033);
    acc = helper_295_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6034);
    acc = helper_295_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6035);
    acc = helper_295_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6036);
    acc = helper_295_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6037);
    acc = helper_295_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6038);
    acc = helper_295_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6039);
    acc = helper_295_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6040);
    acc = helper_295_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6041);
    acc = helper_295_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6042);
    acc = helper_295_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6043);
    acc = helper_295_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6044);
    acc = helper_295_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6045);
    acc = helper_295_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6046);
    acc = helper_295_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6047);
    acc = helper_295_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6048);
    acc = helper_295_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6049);
    acc = helper_295_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6050);
    acc
}

pub fn helper_295_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(295);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9145)
}

pub fn helper_295_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(296);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9146)
}

pub fn helper_295_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(297);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9147)
}

pub fn helper_295_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(298);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9148)
}

pub fn helper_295_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(299);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9149)
}

pub fn helper_295_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(300);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9150)
}

pub fn helper_295_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(301);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9151)
}

pub fn helper_295_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(302);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9152)
}

pub fn helper_295_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(303);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9153)
}

pub fn helper_295_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(304);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9154)
}

pub fn helper_295_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(305);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9155)
}

pub fn helper_295_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(306);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9156)
}

pub fn helper_295_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(307);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9157)
}

pub fn helper_295_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(308);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9158)
}

pub fn helper_295_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(309);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9159)
}

pub fn helper_295_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(310);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9160)
}

pub fn helper_295_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(311);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9161)
}

pub fn helper_295_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(312);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9162)
}

pub fn helper_295_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(313);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9163)
}

pub fn helper_295_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(314);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9164)
}

pub fn helper_295_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(315);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9165)
}

pub fn helper_295_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(316);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9166)
}

pub fn helper_295_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(317);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9167)
}

pub fn helper_295_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(318);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9168)
}

pub fn helper_295_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(319);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9169)
}

pub fn helper_295_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(320);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9170)
}

pub fn helper_295_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(321);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9171)
}

pub fn helper_295_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(322);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9172)
}

pub fn helper_295_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(323);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9173)
}

pub fn helper_295_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(324);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9174)
}

pub fn helper_295_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(325);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9175)
}

pub fn helper_295_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(326);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9176)
}

pub fn helper_295_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(327);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9177)
}

pub fn helper_295_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(328);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9178)
}

pub fn helper_295_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(329);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9179)
}

pub fn helper_295_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(330);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9180)
}
