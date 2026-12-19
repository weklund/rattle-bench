pub fn mix_36(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(53);
    acc = helper_36_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1612);
    acc = helper_36_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1613);
    acc = helper_36_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1614);
    acc = helper_36_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1615);
    acc = helper_36_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1616);
    acc = helper_36_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1617);
    acc = helper_36_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1618);
    acc = helper_36_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1619);
    acc = helper_36_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1620);
    acc = helper_36_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1621);
    acc = helper_36_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1622);
    acc = helper_36_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1623);
    acc = helper_36_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1624);
    acc = helper_36_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1625);
    acc = helper_36_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1626);
    acc = helper_36_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1627);
    acc = helper_36_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1628);
    acc = helper_36_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1629);
    acc = helper_36_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1630);
    acc = helper_36_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1631);
    acc = helper_36_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1632);
    acc = helper_36_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1633);
    acc = helper_36_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1634);
    acc = helper_36_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1635);
    acc = helper_36_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1636);
    acc = helper_36_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1637);
    acc = helper_36_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1638);
    acc = helper_36_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1639);
    acc = helper_36_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1640);
    acc = helper_36_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1641);
    acc = helper_36_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1642);
    acc = helper_36_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1643);
    acc = helper_36_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1644);
    acc = helper_36_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1645);
    acc = helper_36_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1646);
    acc = helper_36_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1647);
    acc
}

pub fn helper_36_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(36);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1116)
}

pub fn helper_36_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(37);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1117)
}

pub fn helper_36_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(38);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1118)
}

pub fn helper_36_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(39);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1119)
}

pub fn helper_36_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(40);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1120)
}

pub fn helper_36_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(41);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1121)
}

pub fn helper_36_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(42);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1122)
}

pub fn helper_36_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(43);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1123)
}

pub fn helper_36_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(44);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1124)
}

pub fn helper_36_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(45);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1125)
}

pub fn helper_36_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(46);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1126)
}

pub fn helper_36_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(47);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1127)
}

pub fn helper_36_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(48);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1128)
}

pub fn helper_36_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(49);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1129)
}

pub fn helper_36_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(50);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1130)
}

pub fn helper_36_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(51);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1131)
}

pub fn helper_36_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(52);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1132)
}

pub fn helper_36_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(53);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1133)
}

pub fn helper_36_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(54);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1134)
}

pub fn helper_36_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(55);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1135)
}

pub fn helper_36_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(56);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1136)
}

pub fn helper_36_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(57);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1137)
}

pub fn helper_36_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(58);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1138)
}

pub fn helper_36_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(59);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1139)
}

pub fn helper_36_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(60);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1140)
}

pub fn helper_36_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(61);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1141)
}

pub fn helper_36_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(62);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1142)
}

pub fn helper_36_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(63);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1143)
}

pub fn helper_36_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(64);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1144)
}

pub fn helper_36_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(65);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1145)
}

pub fn helper_36_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(66);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1146)
}

pub fn helper_36_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(67);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1147)
}

pub fn helper_36_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(68);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1148)
}

pub fn helper_36_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(69);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1149)
}

pub fn helper_36_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(70);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1150)
}

pub fn helper_36_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(71);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1151)
}
