pub fn mix_26(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(43);
    acc = helper_26_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1442);
    acc = helper_26_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1443);
    acc = helper_26_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1444);
    acc = helper_26_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1445);
    acc = helper_26_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1446);
    acc = helper_26_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1447);
    acc = helper_26_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1448);
    acc = helper_26_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1449);
    acc = helper_26_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1450);
    acc = helper_26_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1451);
    acc = helper_26_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1452);
    acc = helper_26_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1453);
    acc = helper_26_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1454);
    acc = helper_26_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1455);
    acc = helper_26_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1456);
    acc = helper_26_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1457);
    acc = helper_26_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1458);
    acc = helper_26_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1459);
    acc = helper_26_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1460);
    acc = helper_26_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1461);
    acc = helper_26_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1462);
    acc = helper_26_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1463);
    acc = helper_26_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1464);
    acc = helper_26_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1465);
    acc = helper_26_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1466);
    acc = helper_26_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1467);
    acc = helper_26_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1468);
    acc = helper_26_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1469);
    acc = helper_26_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1470);
    acc = helper_26_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1471);
    acc = helper_26_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1472);
    acc = helper_26_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1473);
    acc = helper_26_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1474);
    acc = helper_26_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1475);
    acc = helper_26_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1476);
    acc = helper_26_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1477);
    acc
}

pub fn helper_26_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(26);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 806)
}

pub fn helper_26_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(27);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 807)
}

pub fn helper_26_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(28);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 808)
}

pub fn helper_26_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(29);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 809)
}

pub fn helper_26_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(30);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 810)
}

pub fn helper_26_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(31);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 811)
}

pub fn helper_26_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(32);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 812)
}

pub fn helper_26_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(33);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 813)
}

pub fn helper_26_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(34);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 814)
}

pub fn helper_26_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(35);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 815)
}

pub fn helper_26_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(36);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 816)
}

pub fn helper_26_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(37);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 817)
}

pub fn helper_26_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(38);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 818)
}

pub fn helper_26_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(39);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 819)
}

pub fn helper_26_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(40);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 820)
}

pub fn helper_26_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(41);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 821)
}

pub fn helper_26_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(42);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 822)
}

pub fn helper_26_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(43);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 823)
}

pub fn helper_26_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(44);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 824)
}

pub fn helper_26_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(45);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 825)
}

pub fn helper_26_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(46);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 826)
}

pub fn helper_26_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(47);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 827)
}

pub fn helper_26_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(48);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 828)
}

pub fn helper_26_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(49);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 829)
}

pub fn helper_26_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(50);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 830)
}

pub fn helper_26_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(51);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 831)
}

pub fn helper_26_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(52);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 832)
}

pub fn helper_26_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(53);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 833)
}

pub fn helper_26_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(54);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 834)
}

pub fn helper_26_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(55);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 835)
}

pub fn helper_26_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(56);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 836)
}

pub fn helper_26_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(57);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 837)
}

pub fn helper_26_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(58);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 838)
}

pub fn helper_26_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(59);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 839)
}

pub fn helper_26_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(60);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 840)
}

pub fn helper_26_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(61);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 841)
}
