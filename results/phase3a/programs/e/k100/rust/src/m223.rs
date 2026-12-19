pub fn mix_223(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(240);
    acc = helper_223_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4791);
    acc = helper_223_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4792);
    acc = helper_223_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4793);
    acc = helper_223_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4794);
    acc = helper_223_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4795);
    acc = helper_223_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4796);
    acc = helper_223_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4797);
    acc = helper_223_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4798);
    acc = helper_223_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4799);
    acc = helper_223_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4800);
    acc = helper_223_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4801);
    acc = helper_223_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4802);
    acc = helper_223_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4803);
    acc = helper_223_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4804);
    acc = helper_223_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4805);
    acc = helper_223_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4806);
    acc = helper_223_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4807);
    acc = helper_223_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4808);
    acc = helper_223_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4809);
    acc = helper_223_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4810);
    acc = helper_223_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4811);
    acc = helper_223_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4812);
    acc = helper_223_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4813);
    acc = helper_223_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4814);
    acc = helper_223_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4815);
    acc = helper_223_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4816);
    acc = helper_223_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4817);
    acc = helper_223_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4818);
    acc = helper_223_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4819);
    acc = helper_223_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4820);
    acc = helper_223_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4821);
    acc = helper_223_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4822);
    acc = helper_223_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4823);
    acc = helper_223_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4824);
    acc = helper_223_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4825);
    acc = helper_223_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4826);
    acc
}

pub fn helper_223_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(223);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6913)
}

pub fn helper_223_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(224);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6914)
}

pub fn helper_223_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(225);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6915)
}

pub fn helper_223_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(226);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6916)
}

pub fn helper_223_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(227);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6917)
}

pub fn helper_223_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(228);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6918)
}

pub fn helper_223_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(229);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6919)
}

pub fn helper_223_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(230);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6920)
}

pub fn helper_223_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(231);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6921)
}

pub fn helper_223_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(232);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6922)
}

pub fn helper_223_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(233);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6923)
}

pub fn helper_223_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(234);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6924)
}

pub fn helper_223_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(235);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6925)
}

pub fn helper_223_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(236);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6926)
}

pub fn helper_223_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(237);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6927)
}

pub fn helper_223_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(238);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6928)
}

pub fn helper_223_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(239);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6929)
}

pub fn helper_223_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(240);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6930)
}

pub fn helper_223_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(241);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6931)
}

pub fn helper_223_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(242);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6932)
}

pub fn helper_223_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(243);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6933)
}

pub fn helper_223_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(244);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6934)
}

pub fn helper_223_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(245);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6935)
}

pub fn helper_223_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(246);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6936)
}

pub fn helper_223_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(247);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6937)
}

pub fn helper_223_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(248);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6938)
}

pub fn helper_223_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(249);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6939)
}

pub fn helper_223_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(250);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6940)
}

pub fn helper_223_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(251);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6941)
}

pub fn helper_223_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(252);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6942)
}

pub fn helper_223_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(253);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6943)
}

pub fn helper_223_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(254);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6944)
}

pub fn helper_223_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(255);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6945)
}

pub fn helper_223_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(256);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6946)
}

pub fn helper_223_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(257);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6947)
}

pub fn helper_223_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(258);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6948)
}
