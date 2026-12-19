pub fn mix_34(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(51);
    acc = helper_34_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1578);
    acc = helper_34_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1579);
    acc = helper_34_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1580);
    acc = helper_34_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1581);
    acc = helper_34_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1582);
    acc = helper_34_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1583);
    acc = helper_34_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1584);
    acc = helper_34_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1585);
    acc = helper_34_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1586);
    acc = helper_34_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1587);
    acc = helper_34_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1588);
    acc = helper_34_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1589);
    acc = helper_34_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1590);
    acc = helper_34_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1591);
    acc = helper_34_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1592);
    acc = helper_34_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1593);
    acc = helper_34_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1594);
    acc = helper_34_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1595);
    acc = helper_34_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1596);
    acc = helper_34_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1597);
    acc = helper_34_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1598);
    acc = helper_34_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1599);
    acc = helper_34_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1600);
    acc = helper_34_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1601);
    acc = helper_34_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1602);
    acc = helper_34_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1603);
    acc = helper_34_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1604);
    acc = helper_34_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1605);
    acc = helper_34_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1606);
    acc = helper_34_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1607);
    acc = helper_34_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1608);
    acc = helper_34_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1609);
    acc = helper_34_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1610);
    acc = helper_34_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1611);
    acc = helper_34_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1612);
    acc = helper_34_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1613);
    acc
}

pub fn helper_34_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(34);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1054)
}

pub fn helper_34_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(35);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1055)
}

pub fn helper_34_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(36);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1056)
}

pub fn helper_34_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(37);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1057)
}

pub fn helper_34_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(38);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1058)
}

pub fn helper_34_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(39);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1059)
}

pub fn helper_34_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(40);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1060)
}

pub fn helper_34_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(41);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1061)
}

pub fn helper_34_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(42);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1062)
}

pub fn helper_34_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(43);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1063)
}

pub fn helper_34_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(44);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1064)
}

pub fn helper_34_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(45);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1065)
}

pub fn helper_34_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(46);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1066)
}

pub fn helper_34_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(47);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1067)
}

pub fn helper_34_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(48);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1068)
}

pub fn helper_34_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(49);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1069)
}

pub fn helper_34_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(50);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1070)
}

pub fn helper_34_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(51);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1071)
}

pub fn helper_34_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(52);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1072)
}

pub fn helper_34_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(53);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1073)
}

pub fn helper_34_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(54);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1074)
}

pub fn helper_34_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(55);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1075)
}

pub fn helper_34_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(56);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1076)
}

pub fn helper_34_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(57);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1077)
}

pub fn helper_34_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(58);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1078)
}

pub fn helper_34_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(59);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1079)
}

pub fn helper_34_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(60);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1080)
}

pub fn helper_34_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(61);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1081)
}

pub fn helper_34_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(62);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1082)
}

pub fn helper_34_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(63);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1083)
}

pub fn helper_34_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(64);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1084)
}

pub fn helper_34_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(65);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1085)
}

pub fn helper_34_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(66);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1086)
}

pub fn helper_34_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(67);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1087)
}

pub fn helper_34_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(68);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1088)
}

pub fn helper_34_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(69);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1089)
}
