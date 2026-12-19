pub fn mix_194(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(211);
    acc = helper_194_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4298);
    acc = helper_194_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4299);
    acc = helper_194_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4300);
    acc = helper_194_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4301);
    acc = helper_194_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4302);
    acc = helper_194_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4303);
    acc = helper_194_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4304);
    acc = helper_194_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4305);
    acc = helper_194_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4306);
    acc = helper_194_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4307);
    acc = helper_194_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4308);
    acc = helper_194_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4309);
    acc = helper_194_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4310);
    acc = helper_194_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4311);
    acc = helper_194_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4312);
    acc = helper_194_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4313);
    acc = helper_194_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4314);
    acc = helper_194_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4315);
    acc = helper_194_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4316);
    acc = helper_194_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4317);
    acc = helper_194_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4318);
    acc = helper_194_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4319);
    acc = helper_194_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4320);
    acc = helper_194_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4321);
    acc = helper_194_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4322);
    acc = helper_194_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4323);
    acc = helper_194_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4324);
    acc = helper_194_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4325);
    acc = helper_194_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4326);
    acc = helper_194_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4327);
    acc = helper_194_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4328);
    acc = helper_194_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4329);
    acc = helper_194_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4330);
    acc = helper_194_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4331);
    acc = helper_194_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4332);
    acc = helper_194_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4333);
    acc
}

pub fn helper_194_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(194);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6014)
}

pub fn helper_194_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(195);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6015)
}

pub fn helper_194_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(196);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6016)
}

pub fn helper_194_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(197);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6017)
}

pub fn helper_194_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(198);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6018)
}

pub fn helper_194_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(199);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6019)
}

pub fn helper_194_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(200);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6020)
}

pub fn helper_194_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(201);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6021)
}

pub fn helper_194_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(202);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6022)
}

pub fn helper_194_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(203);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6023)
}

pub fn helper_194_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(204);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6024)
}

pub fn helper_194_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(205);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6025)
}

pub fn helper_194_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(206);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6026)
}

pub fn helper_194_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(207);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6027)
}

pub fn helper_194_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(208);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6028)
}

pub fn helper_194_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(209);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6029)
}

pub fn helper_194_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(210);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6030)
}

pub fn helper_194_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(211);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6031)
}

pub fn helper_194_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(212);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6032)
}

pub fn helper_194_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(213);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6033)
}

pub fn helper_194_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(214);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6034)
}

pub fn helper_194_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(215);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6035)
}

pub fn helper_194_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(216);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6036)
}

pub fn helper_194_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(217);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6037)
}

pub fn helper_194_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(218);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6038)
}

pub fn helper_194_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(219);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6039)
}

pub fn helper_194_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(220);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6040)
}

pub fn helper_194_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(221);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6041)
}

pub fn helper_194_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(222);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6042)
}

pub fn helper_194_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(223);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6043)
}

pub fn helper_194_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(224);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6044)
}

pub fn helper_194_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(225);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6045)
}

pub fn helper_194_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(226);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6046)
}

pub fn helper_194_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(227);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6047)
}

pub fn helper_194_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(228);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6048)
}

pub fn helper_194_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(229);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6049)
}
