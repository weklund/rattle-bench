pub fn mix_333(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(350);
    acc = helper_333_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6661);
    acc = helper_333_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6662);
    acc = helper_333_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6663);
    acc = helper_333_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6664);
    acc = helper_333_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6665);
    acc = helper_333_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6666);
    acc = helper_333_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6667);
    acc = helper_333_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6668);
    acc = helper_333_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6669);
    acc = helper_333_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6670);
    acc = helper_333_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6671);
    acc = helper_333_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6672);
    acc = helper_333_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6673);
    acc = helper_333_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6674);
    acc = helper_333_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6675);
    acc = helper_333_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6676);
    acc = helper_333_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6677);
    acc = helper_333_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6678);
    acc = helper_333_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6679);
    acc = helper_333_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6680);
    acc = helper_333_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6681);
    acc = helper_333_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6682);
    acc = helper_333_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6683);
    acc = helper_333_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6684);
    acc = helper_333_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6685);
    acc = helper_333_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6686);
    acc = helper_333_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6687);
    acc = helper_333_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6688);
    acc = helper_333_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6689);
    acc = helper_333_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6690);
    acc = helper_333_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6691);
    acc = helper_333_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6692);
    acc = helper_333_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6693);
    acc = helper_333_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6694);
    acc = helper_333_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6695);
    acc = helper_333_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6696);
    acc
}

pub fn helper_333_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(333);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10323)
}

pub fn helper_333_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(334);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10324)
}

pub fn helper_333_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(335);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10325)
}

pub fn helper_333_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(336);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10326)
}

pub fn helper_333_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(337);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10327)
}

pub fn helper_333_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(338);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10328)
}

pub fn helper_333_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(339);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10329)
}

pub fn helper_333_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(340);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10330)
}

pub fn helper_333_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(341);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10331)
}

pub fn helper_333_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(342);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10332)
}

pub fn helper_333_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(343);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10333)
}

pub fn helper_333_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(344);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10334)
}

pub fn helper_333_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(345);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10335)
}

pub fn helper_333_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(346);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10336)
}

pub fn helper_333_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(347);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10337)
}

pub fn helper_333_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(348);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10338)
}

pub fn helper_333_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(349);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10339)
}

pub fn helper_333_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(350);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10340)
}

pub fn helper_333_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(351);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10341)
}

pub fn helper_333_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(352);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10342)
}

pub fn helper_333_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(353);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10343)
}

pub fn helper_333_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(354);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10344)
}

pub fn helper_333_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(355);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10345)
}

pub fn helper_333_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(356);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10346)
}

pub fn helper_333_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(357);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10347)
}

pub fn helper_333_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(358);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10348)
}

pub fn helper_333_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(359);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10349)
}

pub fn helper_333_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(360);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10350)
}

pub fn helper_333_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(361);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10351)
}

pub fn helper_333_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(362);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10352)
}

pub fn helper_333_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(363);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10353)
}

pub fn helper_333_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(364);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10354)
}

pub fn helper_333_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(365);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10355)
}

pub fn helper_333_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(366);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10356)
}

pub fn helper_333_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(367);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10357)
}

pub fn helper_333_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(368);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10358)
}
