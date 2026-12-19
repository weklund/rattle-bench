pub fn mix_330(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(347);
    acc = helper_330_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6610);
    acc = helper_330_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6611);
    acc = helper_330_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6612);
    acc = helper_330_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6613);
    acc = helper_330_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6614);
    acc = helper_330_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6615);
    acc = helper_330_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6616);
    acc = helper_330_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6617);
    acc = helper_330_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6618);
    acc = helper_330_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6619);
    acc = helper_330_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6620);
    acc = helper_330_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6621);
    acc = helper_330_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6622);
    acc = helper_330_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6623);
    acc = helper_330_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6624);
    acc = helper_330_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6625);
    acc = helper_330_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6626);
    acc = helper_330_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6627);
    acc = helper_330_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6628);
    acc = helper_330_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6629);
    acc = helper_330_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6630);
    acc = helper_330_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6631);
    acc = helper_330_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6632);
    acc = helper_330_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6633);
    acc = helper_330_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6634);
    acc = helper_330_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6635);
    acc = helper_330_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6636);
    acc = helper_330_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6637);
    acc = helper_330_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6638);
    acc = helper_330_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6639);
    acc = helper_330_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6640);
    acc = helper_330_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6641);
    acc = helper_330_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6642);
    acc = helper_330_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6643);
    acc = helper_330_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6644);
    acc = helper_330_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6645);
    acc
}

pub fn helper_330_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(330);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10230)
}

pub fn helper_330_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(331);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10231)
}

pub fn helper_330_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(332);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10232)
}

pub fn helper_330_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(333);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10233)
}

pub fn helper_330_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(334);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10234)
}

pub fn helper_330_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(335);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10235)
}

pub fn helper_330_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(336);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10236)
}

pub fn helper_330_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(337);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10237)
}

pub fn helper_330_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(338);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10238)
}

pub fn helper_330_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(339);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10239)
}

pub fn helper_330_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(340);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10240)
}

pub fn helper_330_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(341);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10241)
}

pub fn helper_330_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(342);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10242)
}

pub fn helper_330_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(343);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10243)
}

pub fn helper_330_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(344);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10244)
}

pub fn helper_330_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(345);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10245)
}

pub fn helper_330_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(346);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10246)
}

pub fn helper_330_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(347);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10247)
}

pub fn helper_330_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(348);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10248)
}

pub fn helper_330_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(349);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10249)
}

pub fn helper_330_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(350);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10250)
}

pub fn helper_330_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(351);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10251)
}

pub fn helper_330_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(352);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10252)
}

pub fn helper_330_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(353);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10253)
}

pub fn helper_330_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(354);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10254)
}

pub fn helper_330_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(355);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10255)
}

pub fn helper_330_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(356);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10256)
}

pub fn helper_330_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(357);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10257)
}

pub fn helper_330_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(358);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10258)
}

pub fn helper_330_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(359);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10259)
}

pub fn helper_330_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(360);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10260)
}

pub fn helper_330_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(361);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10261)
}

pub fn helper_330_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(362);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10262)
}

pub fn helper_330_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(363);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10263)
}

pub fn helper_330_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(364);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10264)
}

pub fn helper_330_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(365);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10265)
}
