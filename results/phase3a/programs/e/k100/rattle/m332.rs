pub fn mix_332(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(349);
    acc = helper_332_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6644);
    acc = helper_332_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6645);
    acc = helper_332_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6646);
    acc = helper_332_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6647);
    acc = helper_332_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6648);
    acc = helper_332_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6649);
    acc = helper_332_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6650);
    acc = helper_332_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6651);
    acc = helper_332_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6652);
    acc = helper_332_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6653);
    acc = helper_332_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6654);
    acc = helper_332_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6655);
    acc = helper_332_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6656);
    acc = helper_332_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6657);
    acc = helper_332_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6658);
    acc = helper_332_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6659);
    acc = helper_332_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6660);
    acc = helper_332_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6661);
    acc = helper_332_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6662);
    acc = helper_332_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6663);
    acc = helper_332_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6664);
    acc = helper_332_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6665);
    acc = helper_332_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6666);
    acc = helper_332_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6667);
    acc = helper_332_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6668);
    acc = helper_332_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6669);
    acc = helper_332_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6670);
    acc = helper_332_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6671);
    acc = helper_332_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6672);
    acc = helper_332_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6673);
    acc = helper_332_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6674);
    acc = helper_332_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6675);
    acc = helper_332_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6676);
    acc = helper_332_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6677);
    acc = helper_332_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6678);
    acc = helper_332_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6679);
    acc
}

pub fn helper_332_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(332);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10292)
}

pub fn helper_332_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(333);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10293)
}

pub fn helper_332_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(334);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10294)
}

pub fn helper_332_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(335);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10295)
}

pub fn helper_332_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(336);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10296)
}

pub fn helper_332_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(337);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10297)
}

pub fn helper_332_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(338);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10298)
}

pub fn helper_332_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(339);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10299)
}

pub fn helper_332_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(340);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10300)
}

pub fn helper_332_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(341);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10301)
}

pub fn helper_332_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(342);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10302)
}

pub fn helper_332_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(343);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10303)
}

pub fn helper_332_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(344);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10304)
}

pub fn helper_332_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(345);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10305)
}

pub fn helper_332_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(346);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10306)
}

pub fn helper_332_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(347);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10307)
}

pub fn helper_332_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(348);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10308)
}

pub fn helper_332_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(349);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10309)
}

pub fn helper_332_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(350);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10310)
}

pub fn helper_332_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(351);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10311)
}

pub fn helper_332_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(352);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10312)
}

pub fn helper_332_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(353);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10313)
}

pub fn helper_332_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(354);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10314)
}

pub fn helper_332_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(355);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10315)
}

pub fn helper_332_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(356);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10316)
}

pub fn helper_332_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(357);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10317)
}

pub fn helper_332_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(358);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10318)
}

pub fn helper_332_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(359);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10319)
}

pub fn helper_332_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(360);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10320)
}

pub fn helper_332_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(361);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10321)
}

pub fn helper_332_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(362);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10322)
}

pub fn helper_332_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(363);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10323)
}

pub fn helper_332_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(364);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10324)
}

pub fn helper_332_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(365);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10325)
}

pub fn helper_332_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(366);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10326)
}

pub fn helper_332_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(367);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10327)
}
