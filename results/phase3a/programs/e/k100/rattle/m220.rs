pub fn mix_220(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(237);
    acc = helper_220_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4740);
    acc = helper_220_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4741);
    acc = helper_220_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4742);
    acc = helper_220_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4743);
    acc = helper_220_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4744);
    acc = helper_220_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4745);
    acc = helper_220_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4746);
    acc = helper_220_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4747);
    acc = helper_220_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4748);
    acc = helper_220_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4749);
    acc = helper_220_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4750);
    acc = helper_220_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4751);
    acc = helper_220_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4752);
    acc = helper_220_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4753);
    acc = helper_220_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4754);
    acc = helper_220_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4755);
    acc = helper_220_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4756);
    acc = helper_220_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4757);
    acc = helper_220_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4758);
    acc = helper_220_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4759);
    acc = helper_220_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4760);
    acc = helper_220_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4761);
    acc = helper_220_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4762);
    acc = helper_220_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4763);
    acc = helper_220_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4764);
    acc = helper_220_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4765);
    acc = helper_220_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4766);
    acc = helper_220_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4767);
    acc = helper_220_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4768);
    acc = helper_220_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4769);
    acc = helper_220_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4770);
    acc = helper_220_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4771);
    acc = helper_220_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4772);
    acc = helper_220_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4773);
    acc = helper_220_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4774);
    acc = helper_220_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4775);
    acc
}

pub fn helper_220_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(220);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6820)
}

pub fn helper_220_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(221);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6821)
}

pub fn helper_220_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(222);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6822)
}

pub fn helper_220_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(223);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6823)
}

pub fn helper_220_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(224);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6824)
}

pub fn helper_220_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(225);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6825)
}

pub fn helper_220_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(226);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6826)
}

pub fn helper_220_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(227);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6827)
}

pub fn helper_220_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(228);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6828)
}

pub fn helper_220_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(229);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6829)
}

pub fn helper_220_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(230);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6830)
}

pub fn helper_220_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(231);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6831)
}

pub fn helper_220_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(232);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6832)
}

pub fn helper_220_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(233);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6833)
}

pub fn helper_220_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(234);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6834)
}

pub fn helper_220_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(235);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6835)
}

pub fn helper_220_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(236);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6836)
}

pub fn helper_220_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(237);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6837)
}

pub fn helper_220_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(238);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6838)
}

pub fn helper_220_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(239);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6839)
}

pub fn helper_220_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(240);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6840)
}

pub fn helper_220_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(241);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6841)
}

pub fn helper_220_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(242);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6842)
}

pub fn helper_220_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(243);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6843)
}

pub fn helper_220_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(244);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6844)
}

pub fn helper_220_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(245);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6845)
}

pub fn helper_220_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(246);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6846)
}

pub fn helper_220_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(247);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6847)
}

pub fn helper_220_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(248);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6848)
}

pub fn helper_220_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(249);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6849)
}

pub fn helper_220_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(250);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6850)
}

pub fn helper_220_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(251);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6851)
}

pub fn helper_220_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(252);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6852)
}

pub fn helper_220_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(253);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6853)
}

pub fn helper_220_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(254);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6854)
}

pub fn helper_220_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(255);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6855)
}
