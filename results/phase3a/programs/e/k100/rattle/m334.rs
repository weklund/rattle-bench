pub fn mix_334(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(351);
    acc = helper_334_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6678);
    acc = helper_334_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6679);
    acc = helper_334_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6680);
    acc = helper_334_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6681);
    acc = helper_334_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6682);
    acc = helper_334_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6683);
    acc = helper_334_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6684);
    acc = helper_334_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6685);
    acc = helper_334_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6686);
    acc = helper_334_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6687);
    acc = helper_334_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6688);
    acc = helper_334_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6689);
    acc = helper_334_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6690);
    acc = helper_334_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6691);
    acc = helper_334_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6692);
    acc = helper_334_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6693);
    acc = helper_334_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6694);
    acc = helper_334_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6695);
    acc = helper_334_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6696);
    acc = helper_334_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6697);
    acc = helper_334_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6698);
    acc = helper_334_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6699);
    acc = helper_334_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6700);
    acc = helper_334_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6701);
    acc = helper_334_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6702);
    acc = helper_334_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6703);
    acc = helper_334_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6704);
    acc = helper_334_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6705);
    acc = helper_334_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6706);
    acc = helper_334_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6707);
    acc = helper_334_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6708);
    acc = helper_334_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6709);
    acc = helper_334_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6710);
    acc = helper_334_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6711);
    acc = helper_334_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6712);
    acc = helper_334_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6713);
    acc
}

pub fn helper_334_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(334);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10354)
}

pub fn helper_334_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(335);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10355)
}

pub fn helper_334_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(336);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10356)
}

pub fn helper_334_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(337);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10357)
}

pub fn helper_334_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(338);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10358)
}

pub fn helper_334_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(339);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10359)
}

pub fn helper_334_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(340);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10360)
}

pub fn helper_334_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(341);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10361)
}

pub fn helper_334_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(342);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10362)
}

pub fn helper_334_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(343);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10363)
}

pub fn helper_334_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(344);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10364)
}

pub fn helper_334_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(345);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10365)
}

pub fn helper_334_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(346);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10366)
}

pub fn helper_334_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(347);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10367)
}

pub fn helper_334_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(348);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10368)
}

pub fn helper_334_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(349);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10369)
}

pub fn helper_334_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(350);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10370)
}

pub fn helper_334_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(351);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10371)
}

pub fn helper_334_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(352);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10372)
}

pub fn helper_334_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(353);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10373)
}

pub fn helper_334_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(354);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10374)
}

pub fn helper_334_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(355);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10375)
}

pub fn helper_334_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(356);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10376)
}

pub fn helper_334_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(357);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10377)
}

pub fn helper_334_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(358);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10378)
}

pub fn helper_334_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(359);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10379)
}

pub fn helper_334_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(360);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10380)
}

pub fn helper_334_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(361);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10381)
}

pub fn helper_334_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(362);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10382)
}

pub fn helper_334_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(363);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10383)
}

pub fn helper_334_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(364);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10384)
}

pub fn helper_334_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(365);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10385)
}

pub fn helper_334_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(366);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10386)
}

pub fn helper_334_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(367);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10387)
}

pub fn helper_334_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(368);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10388)
}

pub fn helper_334_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(369);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10389)
}
