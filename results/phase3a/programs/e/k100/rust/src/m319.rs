pub fn mix_319(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(336);
    acc = helper_319_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6423);
    acc = helper_319_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6424);
    acc = helper_319_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6425);
    acc = helper_319_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6426);
    acc = helper_319_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6427);
    acc = helper_319_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6428);
    acc = helper_319_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6429);
    acc = helper_319_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6430);
    acc = helper_319_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6431);
    acc = helper_319_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6432);
    acc = helper_319_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6433);
    acc = helper_319_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6434);
    acc = helper_319_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6435);
    acc = helper_319_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6436);
    acc = helper_319_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6437);
    acc = helper_319_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6438);
    acc = helper_319_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6439);
    acc = helper_319_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6440);
    acc = helper_319_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6441);
    acc = helper_319_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6442);
    acc = helper_319_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6443);
    acc = helper_319_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6444);
    acc = helper_319_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6445);
    acc = helper_319_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6446);
    acc = helper_319_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6447);
    acc = helper_319_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6448);
    acc = helper_319_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6449);
    acc = helper_319_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6450);
    acc = helper_319_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6451);
    acc = helper_319_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6452);
    acc = helper_319_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6453);
    acc = helper_319_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6454);
    acc = helper_319_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6455);
    acc = helper_319_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6456);
    acc = helper_319_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6457);
    acc = helper_319_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6458);
    acc
}

pub fn helper_319_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(319);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9889)
}

pub fn helper_319_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(320);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9890)
}

pub fn helper_319_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(321);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9891)
}

pub fn helper_319_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(322);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9892)
}

pub fn helper_319_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(323);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9893)
}

pub fn helper_319_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(324);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9894)
}

pub fn helper_319_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(325);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9895)
}

pub fn helper_319_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(326);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9896)
}

pub fn helper_319_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(327);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9897)
}

pub fn helper_319_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(328);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9898)
}

pub fn helper_319_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(329);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9899)
}

pub fn helper_319_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(330);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9900)
}

pub fn helper_319_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(331);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9901)
}

pub fn helper_319_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(332);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9902)
}

pub fn helper_319_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(333);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9903)
}

pub fn helper_319_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(334);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9904)
}

pub fn helper_319_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(335);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9905)
}

pub fn helper_319_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(336);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9906)
}

pub fn helper_319_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(337);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9907)
}

pub fn helper_319_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(338);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9908)
}

pub fn helper_319_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(339);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9909)
}

pub fn helper_319_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(340);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9910)
}

pub fn helper_319_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(341);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9911)
}

pub fn helper_319_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(342);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9912)
}

pub fn helper_319_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(343);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9913)
}

pub fn helper_319_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(344);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9914)
}

pub fn helper_319_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(345);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9915)
}

pub fn helper_319_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(346);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9916)
}

pub fn helper_319_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(347);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9917)
}

pub fn helper_319_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(348);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9918)
}

pub fn helper_319_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(349);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9919)
}

pub fn helper_319_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(350);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9920)
}

pub fn helper_319_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(351);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9921)
}

pub fn helper_319_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(352);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9922)
}

pub fn helper_319_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(353);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9923)
}

pub fn helper_319_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(354);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9924)
}
