pub fn mix_224(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(241);
    acc = helper_224_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4808);
    acc = helper_224_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4809);
    acc = helper_224_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4810);
    acc = helper_224_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4811);
    acc = helper_224_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4812);
    acc = helper_224_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4813);
    acc = helper_224_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4814);
    acc = helper_224_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4815);
    acc = helper_224_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4816);
    acc = helper_224_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4817);
    acc = helper_224_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4818);
    acc = helper_224_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4819);
    acc = helper_224_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4820);
    acc = helper_224_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4821);
    acc = helper_224_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4822);
    acc = helper_224_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4823);
    acc = helper_224_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4824);
    acc = helper_224_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4825);
    acc = helper_224_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4826);
    acc = helper_224_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4827);
    acc = helper_224_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4828);
    acc = helper_224_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4829);
    acc = helper_224_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4830);
    acc = helper_224_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4831);
    acc = helper_224_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4832);
    acc = helper_224_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4833);
    acc = helper_224_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4834);
    acc = helper_224_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4835);
    acc = helper_224_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4836);
    acc = helper_224_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4837);
    acc = helper_224_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4838);
    acc = helper_224_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4839);
    acc = helper_224_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4840);
    acc = helper_224_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4841);
    acc = helper_224_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4842);
    acc = helper_224_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4843);
    acc
}

pub fn helper_224_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(224);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6944)
}

pub fn helper_224_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(225);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6945)
}

pub fn helper_224_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(226);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6946)
}

pub fn helper_224_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(227);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6947)
}

pub fn helper_224_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(228);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6948)
}

pub fn helper_224_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(229);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6949)
}

pub fn helper_224_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(230);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6950)
}

pub fn helper_224_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(231);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6951)
}

pub fn helper_224_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(232);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6952)
}

pub fn helper_224_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(233);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6953)
}

pub fn helper_224_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(234);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6954)
}

pub fn helper_224_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(235);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6955)
}

pub fn helper_224_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(236);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6956)
}

pub fn helper_224_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(237);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6957)
}

pub fn helper_224_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(238);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6958)
}

pub fn helper_224_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(239);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6959)
}

pub fn helper_224_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(240);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6960)
}

pub fn helper_224_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(241);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6961)
}

pub fn helper_224_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(242);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6962)
}

pub fn helper_224_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(243);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6963)
}

pub fn helper_224_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(244);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6964)
}

pub fn helper_224_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(245);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6965)
}

pub fn helper_224_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(246);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6966)
}

pub fn helper_224_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(247);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6967)
}

pub fn helper_224_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(248);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6968)
}

pub fn helper_224_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(249);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6969)
}

pub fn helper_224_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(250);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6970)
}

pub fn helper_224_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(251);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6971)
}

pub fn helper_224_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(252);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6972)
}

pub fn helper_224_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(253);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6973)
}

pub fn helper_224_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(254);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6974)
}

pub fn helper_224_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(255);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6975)
}

pub fn helper_224_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(256);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6976)
}

pub fn helper_224_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(257);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6977)
}

pub fn helper_224_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(258);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6978)
}

pub fn helper_224_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(259);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6979)
}
