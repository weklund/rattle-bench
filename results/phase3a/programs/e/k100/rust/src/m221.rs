pub fn mix_221(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(238);
    acc = helper_221_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4757);
    acc = helper_221_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4758);
    acc = helper_221_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4759);
    acc = helper_221_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4760);
    acc = helper_221_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4761);
    acc = helper_221_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4762);
    acc = helper_221_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4763);
    acc = helper_221_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4764);
    acc = helper_221_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4765);
    acc = helper_221_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4766);
    acc = helper_221_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4767);
    acc = helper_221_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4768);
    acc = helper_221_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4769);
    acc = helper_221_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4770);
    acc = helper_221_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4771);
    acc = helper_221_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4772);
    acc = helper_221_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4773);
    acc = helper_221_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4774);
    acc = helper_221_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4775);
    acc = helper_221_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4776);
    acc = helper_221_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4777);
    acc = helper_221_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4778);
    acc = helper_221_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4779);
    acc = helper_221_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4780);
    acc = helper_221_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4781);
    acc = helper_221_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4782);
    acc = helper_221_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4783);
    acc = helper_221_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4784);
    acc = helper_221_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4785);
    acc = helper_221_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4786);
    acc = helper_221_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4787);
    acc = helper_221_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4788);
    acc = helper_221_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4789);
    acc = helper_221_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4790);
    acc = helper_221_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4791);
    acc = helper_221_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4792);
    acc
}

pub fn helper_221_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(221);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6851)
}

pub fn helper_221_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(222);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6852)
}

pub fn helper_221_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(223);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6853)
}

pub fn helper_221_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(224);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6854)
}

pub fn helper_221_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(225);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6855)
}

pub fn helper_221_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(226);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6856)
}

pub fn helper_221_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(227);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6857)
}

pub fn helper_221_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(228);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6858)
}

pub fn helper_221_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(229);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6859)
}

pub fn helper_221_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(230);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6860)
}

pub fn helper_221_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(231);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6861)
}

pub fn helper_221_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(232);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6862)
}

pub fn helper_221_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(233);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6863)
}

pub fn helper_221_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(234);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6864)
}

pub fn helper_221_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(235);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6865)
}

pub fn helper_221_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(236);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6866)
}

pub fn helper_221_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(237);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6867)
}

pub fn helper_221_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(238);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6868)
}

pub fn helper_221_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(239);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6869)
}

pub fn helper_221_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(240);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6870)
}

pub fn helper_221_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(241);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6871)
}

pub fn helper_221_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(242);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6872)
}

pub fn helper_221_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(243);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6873)
}

pub fn helper_221_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(244);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6874)
}

pub fn helper_221_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(245);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6875)
}

pub fn helper_221_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(246);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6876)
}

pub fn helper_221_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(247);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6877)
}

pub fn helper_221_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(248);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6878)
}

pub fn helper_221_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(249);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6879)
}

pub fn helper_221_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(250);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6880)
}

pub fn helper_221_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(251);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6881)
}

pub fn helper_221_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(252);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6882)
}

pub fn helper_221_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(253);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6883)
}

pub fn helper_221_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(254);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6884)
}

pub fn helper_221_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(255);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6885)
}

pub fn helper_221_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(256);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6886)
}
