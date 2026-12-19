pub fn mix_33(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(50);
    acc = helper_33_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1561);
    acc = helper_33_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1562);
    acc = helper_33_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1563);
    acc = helper_33_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1564);
    acc = helper_33_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1565);
    acc = helper_33_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1566);
    acc = helper_33_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1567);
    acc = helper_33_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1568);
    acc = helper_33_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1569);
    acc = helper_33_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1570);
    acc = helper_33_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1571);
    acc = helper_33_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1572);
    acc = helper_33_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1573);
    acc = helper_33_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1574);
    acc = helper_33_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1575);
    acc = helper_33_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1576);
    acc = helper_33_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1577);
    acc = helper_33_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1578);
    acc = helper_33_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1579);
    acc = helper_33_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1580);
    acc = helper_33_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1581);
    acc = helper_33_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1582);
    acc = helper_33_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1583);
    acc = helper_33_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1584);
    acc = helper_33_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1585);
    acc = helper_33_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1586);
    acc = helper_33_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1587);
    acc = helper_33_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1588);
    acc = helper_33_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1589);
    acc = helper_33_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1590);
    acc = helper_33_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1591);
    acc = helper_33_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1592);
    acc = helper_33_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1593);
    acc = helper_33_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1594);
    acc = helper_33_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1595);
    acc = helper_33_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1596);
    acc
}

pub fn helper_33_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(33);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1023)
}

pub fn helper_33_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(34);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1024)
}

pub fn helper_33_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(35);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1025)
}

pub fn helper_33_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(36);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1026)
}

pub fn helper_33_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(37);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1027)
}

pub fn helper_33_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(38);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1028)
}

pub fn helper_33_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(39);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1029)
}

pub fn helper_33_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(40);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1030)
}

pub fn helper_33_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(41);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1031)
}

pub fn helper_33_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(42);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1032)
}

pub fn helper_33_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(43);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1033)
}

pub fn helper_33_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(44);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1034)
}

pub fn helper_33_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(45);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1035)
}

pub fn helper_33_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(46);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1036)
}

pub fn helper_33_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(47);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1037)
}

pub fn helper_33_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(48);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1038)
}

pub fn helper_33_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(49);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1039)
}

pub fn helper_33_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(50);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1040)
}

pub fn helper_33_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(51);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1041)
}

pub fn helper_33_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(52);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1042)
}

pub fn helper_33_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(53);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1043)
}

pub fn helper_33_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(54);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1044)
}

pub fn helper_33_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(55);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1045)
}

pub fn helper_33_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(56);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1046)
}

pub fn helper_33_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(57);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1047)
}

pub fn helper_33_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(58);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1048)
}

pub fn helper_33_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(59);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1049)
}

pub fn helper_33_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(60);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1050)
}

pub fn helper_33_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(61);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1051)
}

pub fn helper_33_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(62);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1052)
}

pub fn helper_33_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(63);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1053)
}

pub fn helper_33_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(64);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1054)
}

pub fn helper_33_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(65);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1055)
}

pub fn helper_33_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(66);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1056)
}

pub fn helper_33_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(67);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1057)
}

pub fn helper_33_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(68);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1058)
}
