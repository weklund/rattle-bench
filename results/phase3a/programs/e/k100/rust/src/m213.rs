pub fn mix_213(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(230);
    acc = helper_213_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4621);
    acc = helper_213_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4622);
    acc = helper_213_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4623);
    acc = helper_213_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4624);
    acc = helper_213_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4625);
    acc = helper_213_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4626);
    acc = helper_213_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4627);
    acc = helper_213_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4628);
    acc = helper_213_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4629);
    acc = helper_213_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4630);
    acc = helper_213_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4631);
    acc = helper_213_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4632);
    acc = helper_213_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4633);
    acc = helper_213_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4634);
    acc = helper_213_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4635);
    acc = helper_213_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4636);
    acc = helper_213_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4637);
    acc = helper_213_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4638);
    acc = helper_213_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4639);
    acc = helper_213_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4640);
    acc = helper_213_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4641);
    acc = helper_213_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4642);
    acc = helper_213_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4643);
    acc = helper_213_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4644);
    acc = helper_213_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4645);
    acc = helper_213_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4646);
    acc = helper_213_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4647);
    acc = helper_213_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4648);
    acc = helper_213_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4649);
    acc = helper_213_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4650);
    acc = helper_213_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4651);
    acc = helper_213_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4652);
    acc = helper_213_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4653);
    acc = helper_213_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4654);
    acc = helper_213_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4655);
    acc = helper_213_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4656);
    acc
}

pub fn helper_213_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(213);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6603)
}

pub fn helper_213_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(214);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6604)
}

pub fn helper_213_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(215);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6605)
}

pub fn helper_213_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(216);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6606)
}

pub fn helper_213_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(217);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6607)
}

pub fn helper_213_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(218);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6608)
}

pub fn helper_213_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(219);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6609)
}

pub fn helper_213_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(220);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6610)
}

pub fn helper_213_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(221);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6611)
}

pub fn helper_213_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(222);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6612)
}

pub fn helper_213_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(223);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6613)
}

pub fn helper_213_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(224);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6614)
}

pub fn helper_213_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(225);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6615)
}

pub fn helper_213_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(226);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6616)
}

pub fn helper_213_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(227);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6617)
}

pub fn helper_213_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(228);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6618)
}

pub fn helper_213_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(229);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6619)
}

pub fn helper_213_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(230);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6620)
}

pub fn helper_213_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(231);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6621)
}

pub fn helper_213_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(232);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6622)
}

pub fn helper_213_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(233);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6623)
}

pub fn helper_213_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(234);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6624)
}

pub fn helper_213_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(235);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6625)
}

pub fn helper_213_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(236);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6626)
}

pub fn helper_213_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(237);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6627)
}

pub fn helper_213_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(238);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6628)
}

pub fn helper_213_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(239);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6629)
}

pub fn helper_213_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(240);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6630)
}

pub fn helper_213_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(241);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6631)
}

pub fn helper_213_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(242);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6632)
}

pub fn helper_213_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(243);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6633)
}

pub fn helper_213_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(244);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6634)
}

pub fn helper_213_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(245);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6635)
}

pub fn helper_213_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(246);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6636)
}

pub fn helper_213_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(247);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6637)
}

pub fn helper_213_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(248);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6638)
}
