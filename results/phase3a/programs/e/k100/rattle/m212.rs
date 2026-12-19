pub fn mix_212(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(229);
    acc = helper_212_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4604);
    acc = helper_212_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4605);
    acc = helper_212_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4606);
    acc = helper_212_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4607);
    acc = helper_212_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4608);
    acc = helper_212_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4609);
    acc = helper_212_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4610);
    acc = helper_212_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4611);
    acc = helper_212_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4612);
    acc = helper_212_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4613);
    acc = helper_212_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4614);
    acc = helper_212_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4615);
    acc = helper_212_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4616);
    acc = helper_212_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4617);
    acc = helper_212_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4618);
    acc = helper_212_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4619);
    acc = helper_212_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4620);
    acc = helper_212_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4621);
    acc = helper_212_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4622);
    acc = helper_212_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4623);
    acc = helper_212_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4624);
    acc = helper_212_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4625);
    acc = helper_212_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4626);
    acc = helper_212_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4627);
    acc = helper_212_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4628);
    acc = helper_212_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4629);
    acc = helper_212_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4630);
    acc = helper_212_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4631);
    acc = helper_212_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4632);
    acc = helper_212_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4633);
    acc = helper_212_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4634);
    acc = helper_212_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4635);
    acc = helper_212_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4636);
    acc = helper_212_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4637);
    acc = helper_212_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4638);
    acc = helper_212_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4639);
    acc
}

pub fn helper_212_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(212);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6572)
}

pub fn helper_212_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(213);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6573)
}

pub fn helper_212_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(214);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6574)
}

pub fn helper_212_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(215);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6575)
}

pub fn helper_212_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(216);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6576)
}

pub fn helper_212_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(217);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6577)
}

pub fn helper_212_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(218);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6578)
}

pub fn helper_212_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(219);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6579)
}

pub fn helper_212_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(220);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6580)
}

pub fn helper_212_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(221);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6581)
}

pub fn helper_212_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(222);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6582)
}

pub fn helper_212_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(223);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6583)
}

pub fn helper_212_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(224);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6584)
}

pub fn helper_212_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(225);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6585)
}

pub fn helper_212_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(226);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6586)
}

pub fn helper_212_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(227);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6587)
}

pub fn helper_212_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(228);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6588)
}

pub fn helper_212_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(229);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6589)
}

pub fn helper_212_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(230);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6590)
}

pub fn helper_212_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(231);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6591)
}

pub fn helper_212_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(232);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6592)
}

pub fn helper_212_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(233);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6593)
}

pub fn helper_212_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(234);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6594)
}

pub fn helper_212_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(235);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6595)
}

pub fn helper_212_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(236);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6596)
}

pub fn helper_212_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(237);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6597)
}

pub fn helper_212_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(238);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6598)
}

pub fn helper_212_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(239);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6599)
}

pub fn helper_212_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(240);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6600)
}

pub fn helper_212_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(241);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6601)
}

pub fn helper_212_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(242);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6602)
}

pub fn helper_212_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(243);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6603)
}

pub fn helper_212_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(244);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6604)
}

pub fn helper_212_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(245);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6605)
}

pub fn helper_212_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(246);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6606)
}

pub fn helper_212_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(247);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6607)
}
