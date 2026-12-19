pub fn mix_35(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(52);
    acc = helper_35_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1595);
    acc = helper_35_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1596);
    acc = helper_35_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1597);
    acc = helper_35_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1598);
    acc = helper_35_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1599);
    acc = helper_35_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1600);
    acc = helper_35_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1601);
    acc = helper_35_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1602);
    acc = helper_35_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1603);
    acc = helper_35_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1604);
    acc = helper_35_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1605);
    acc = helper_35_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1606);
    acc = helper_35_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1607);
    acc = helper_35_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1608);
    acc = helper_35_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1609);
    acc = helper_35_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1610);
    acc = helper_35_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1611);
    acc = helper_35_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1612);
    acc = helper_35_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1613);
    acc = helper_35_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1614);
    acc = helper_35_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1615);
    acc = helper_35_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1616);
    acc = helper_35_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1617);
    acc = helper_35_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1618);
    acc = helper_35_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1619);
    acc = helper_35_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1620);
    acc = helper_35_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1621);
    acc = helper_35_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1622);
    acc = helper_35_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1623);
    acc = helper_35_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1624);
    acc = helper_35_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1625);
    acc = helper_35_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1626);
    acc = helper_35_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1627);
    acc = helper_35_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1628);
    acc = helper_35_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1629);
    acc = helper_35_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1630);
    acc
}

pub fn helper_35_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(35);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1085)
}

pub fn helper_35_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(36);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1086)
}

pub fn helper_35_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(37);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1087)
}

pub fn helper_35_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(38);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1088)
}

pub fn helper_35_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(39);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1089)
}

pub fn helper_35_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(40);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1090)
}

pub fn helper_35_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(41);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1091)
}

pub fn helper_35_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(42);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1092)
}

pub fn helper_35_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(43);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1093)
}

pub fn helper_35_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(44);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1094)
}

pub fn helper_35_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(45);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1095)
}

pub fn helper_35_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(46);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1096)
}

pub fn helper_35_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(47);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1097)
}

pub fn helper_35_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(48);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1098)
}

pub fn helper_35_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(49);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1099)
}

pub fn helper_35_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(50);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1100)
}

pub fn helper_35_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(51);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1101)
}

pub fn helper_35_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(52);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1102)
}

pub fn helper_35_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(53);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1103)
}

pub fn helper_35_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(54);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1104)
}

pub fn helper_35_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(55);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1105)
}

pub fn helper_35_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(56);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1106)
}

pub fn helper_35_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(57);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1107)
}

pub fn helper_35_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(58);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1108)
}

pub fn helper_35_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(59);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1109)
}

pub fn helper_35_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(60);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1110)
}

pub fn helper_35_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(61);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1111)
}

pub fn helper_35_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(62);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1112)
}

pub fn helper_35_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(63);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1113)
}

pub fn helper_35_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(64);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1114)
}

pub fn helper_35_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(65);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1115)
}

pub fn helper_35_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(66);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1116)
}

pub fn helper_35_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(67);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1117)
}

pub fn helper_35_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(68);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1118)
}

pub fn helper_35_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(69);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1119)
}

pub fn helper_35_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(70);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1120)
}
