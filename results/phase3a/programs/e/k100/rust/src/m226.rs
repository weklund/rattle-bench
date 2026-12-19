pub fn mix_226(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(243);
    acc = helper_226_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4842);
    acc = helper_226_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4843);
    acc = helper_226_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4844);
    acc = helper_226_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4845);
    acc = helper_226_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4846);
    acc = helper_226_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4847);
    acc = helper_226_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4848);
    acc = helper_226_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4849);
    acc = helper_226_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4850);
    acc = helper_226_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4851);
    acc = helper_226_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4852);
    acc = helper_226_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4853);
    acc = helper_226_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4854);
    acc = helper_226_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4855);
    acc = helper_226_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4856);
    acc = helper_226_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4857);
    acc = helper_226_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4858);
    acc = helper_226_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4859);
    acc = helper_226_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4860);
    acc = helper_226_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4861);
    acc = helper_226_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4862);
    acc = helper_226_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4863);
    acc = helper_226_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4864);
    acc = helper_226_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4865);
    acc = helper_226_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4866);
    acc = helper_226_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4867);
    acc = helper_226_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4868);
    acc = helper_226_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4869);
    acc = helper_226_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4870);
    acc = helper_226_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4871);
    acc = helper_226_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4872);
    acc = helper_226_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4873);
    acc = helper_226_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4874);
    acc = helper_226_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4875);
    acc = helper_226_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4876);
    acc = helper_226_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4877);
    acc
}

pub fn helper_226_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(226);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7006)
}

pub fn helper_226_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(227);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7007)
}

pub fn helper_226_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(228);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7008)
}

pub fn helper_226_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(229);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7009)
}

pub fn helper_226_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(230);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7010)
}

pub fn helper_226_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(231);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7011)
}

pub fn helper_226_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(232);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7012)
}

pub fn helper_226_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(233);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7013)
}

pub fn helper_226_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(234);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7014)
}

pub fn helper_226_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(235);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7015)
}

pub fn helper_226_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(236);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7016)
}

pub fn helper_226_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(237);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7017)
}

pub fn helper_226_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(238);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7018)
}

pub fn helper_226_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(239);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7019)
}

pub fn helper_226_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(240);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7020)
}

pub fn helper_226_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(241);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7021)
}

pub fn helper_226_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(242);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7022)
}

pub fn helper_226_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(243);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7023)
}

pub fn helper_226_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(244);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7024)
}

pub fn helper_226_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(245);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7025)
}

pub fn helper_226_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(246);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7026)
}

pub fn helper_226_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(247);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7027)
}

pub fn helper_226_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(248);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7028)
}

pub fn helper_226_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(249);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7029)
}

pub fn helper_226_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(250);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7030)
}

pub fn helper_226_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(251);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7031)
}

pub fn helper_226_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(252);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7032)
}

pub fn helper_226_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(253);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7033)
}

pub fn helper_226_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(254);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7034)
}

pub fn helper_226_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(255);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7035)
}

pub fn helper_226_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(256);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7036)
}

pub fn helper_226_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(257);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7037)
}

pub fn helper_226_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(258);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7038)
}

pub fn helper_226_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(259);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7039)
}

pub fn helper_226_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(260);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7040)
}

pub fn helper_226_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(261);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7041)
}
