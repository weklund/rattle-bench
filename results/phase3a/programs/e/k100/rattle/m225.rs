pub fn mix_225(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(242);
    acc = helper_225_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4825);
    acc = helper_225_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4826);
    acc = helper_225_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4827);
    acc = helper_225_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4828);
    acc = helper_225_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4829);
    acc = helper_225_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4830);
    acc = helper_225_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4831);
    acc = helper_225_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4832);
    acc = helper_225_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4833);
    acc = helper_225_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4834);
    acc = helper_225_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4835);
    acc = helper_225_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4836);
    acc = helper_225_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4837);
    acc = helper_225_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4838);
    acc = helper_225_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4839);
    acc = helper_225_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4840);
    acc = helper_225_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4841);
    acc = helper_225_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4842);
    acc = helper_225_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4843);
    acc = helper_225_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4844);
    acc = helper_225_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4845);
    acc = helper_225_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4846);
    acc = helper_225_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4847);
    acc = helper_225_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4848);
    acc = helper_225_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4849);
    acc = helper_225_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4850);
    acc = helper_225_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4851);
    acc = helper_225_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4852);
    acc = helper_225_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4853);
    acc = helper_225_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4854);
    acc = helper_225_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4855);
    acc = helper_225_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4856);
    acc = helper_225_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4857);
    acc = helper_225_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4858);
    acc = helper_225_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4859);
    acc = helper_225_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4860);
    acc
}

pub fn helper_225_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(225);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6975)
}

pub fn helper_225_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(226);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6976)
}

pub fn helper_225_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(227);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6977)
}

pub fn helper_225_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(228);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6978)
}

pub fn helper_225_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(229);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6979)
}

pub fn helper_225_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(230);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6980)
}

pub fn helper_225_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(231);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6981)
}

pub fn helper_225_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(232);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6982)
}

pub fn helper_225_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(233);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6983)
}

pub fn helper_225_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(234);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6984)
}

pub fn helper_225_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(235);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6985)
}

pub fn helper_225_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(236);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6986)
}

pub fn helper_225_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(237);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6987)
}

pub fn helper_225_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(238);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6988)
}

pub fn helper_225_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(239);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6989)
}

pub fn helper_225_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(240);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6990)
}

pub fn helper_225_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(241);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6991)
}

pub fn helper_225_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(242);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6992)
}

pub fn helper_225_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(243);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6993)
}

pub fn helper_225_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(244);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6994)
}

pub fn helper_225_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(245);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6995)
}

pub fn helper_225_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(246);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6996)
}

pub fn helper_225_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(247);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6997)
}

pub fn helper_225_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(248);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6998)
}

pub fn helper_225_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(249);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6999)
}

pub fn helper_225_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(250);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7000)
}

pub fn helper_225_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(251);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7001)
}

pub fn helper_225_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(252);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7002)
}

pub fn helper_225_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(253);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7003)
}

pub fn helper_225_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(254);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7004)
}

pub fn helper_225_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(255);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7005)
}

pub fn helper_225_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(256);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7006)
}

pub fn helper_225_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(257);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7007)
}

pub fn helper_225_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(258);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7008)
}

pub fn helper_225_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(259);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7009)
}

pub fn helper_225_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(260);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7010)
}
