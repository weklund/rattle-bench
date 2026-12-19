pub fn mix_219(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(236);
    acc = helper_219_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4723);
    acc = helper_219_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4724);
    acc = helper_219_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4725);
    acc = helper_219_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4726);
    acc = helper_219_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4727);
    acc = helper_219_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4728);
    acc = helper_219_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4729);
    acc = helper_219_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4730);
    acc = helper_219_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4731);
    acc = helper_219_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4732);
    acc = helper_219_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4733);
    acc = helper_219_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4734);
    acc = helper_219_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4735);
    acc = helper_219_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4736);
    acc = helper_219_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4737);
    acc = helper_219_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4738);
    acc = helper_219_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4739);
    acc = helper_219_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4740);
    acc = helper_219_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4741);
    acc = helper_219_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4742);
    acc = helper_219_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4743);
    acc = helper_219_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4744);
    acc = helper_219_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4745);
    acc = helper_219_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4746);
    acc = helper_219_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4747);
    acc = helper_219_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4748);
    acc = helper_219_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4749);
    acc = helper_219_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4750);
    acc = helper_219_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4751);
    acc = helper_219_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4752);
    acc = helper_219_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4753);
    acc = helper_219_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4754);
    acc = helper_219_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4755);
    acc = helper_219_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4756);
    acc = helper_219_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4757);
    acc = helper_219_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4758);
    acc
}

pub fn helper_219_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(219);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6789)
}

pub fn helper_219_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(220);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6790)
}

pub fn helper_219_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(221);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6791)
}

pub fn helper_219_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(222);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6792)
}

pub fn helper_219_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(223);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6793)
}

pub fn helper_219_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(224);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6794)
}

pub fn helper_219_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(225);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6795)
}

pub fn helper_219_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(226);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6796)
}

pub fn helper_219_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(227);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6797)
}

pub fn helper_219_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(228);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6798)
}

pub fn helper_219_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(229);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6799)
}

pub fn helper_219_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(230);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6800)
}

pub fn helper_219_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(231);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6801)
}

pub fn helper_219_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(232);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6802)
}

pub fn helper_219_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(233);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6803)
}

pub fn helper_219_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(234);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6804)
}

pub fn helper_219_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(235);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6805)
}

pub fn helper_219_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(236);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6806)
}

pub fn helper_219_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(237);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6807)
}

pub fn helper_219_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(238);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6808)
}

pub fn helper_219_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(239);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6809)
}

pub fn helper_219_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(240);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6810)
}

pub fn helper_219_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(241);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6811)
}

pub fn helper_219_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(242);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6812)
}

pub fn helper_219_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(243);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6813)
}

pub fn helper_219_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(244);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6814)
}

pub fn helper_219_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(245);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6815)
}

pub fn helper_219_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(246);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6816)
}

pub fn helper_219_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(247);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6817)
}

pub fn helper_219_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(248);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6818)
}

pub fn helper_219_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(249);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6819)
}

pub fn helper_219_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(250);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6820)
}

pub fn helper_219_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(251);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6821)
}

pub fn helper_219_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(252);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6822)
}

pub fn helper_219_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(253);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6823)
}

pub fn helper_219_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(254);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6824)
}
