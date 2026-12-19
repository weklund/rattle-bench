pub fn mix_37(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(54);
    acc = helper_37_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1629);
    acc = helper_37_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1630);
    acc = helper_37_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1631);
    acc = helper_37_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1632);
    acc = helper_37_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1633);
    acc = helper_37_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1634);
    acc = helper_37_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1635);
    acc = helper_37_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1636);
    acc = helper_37_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1637);
    acc = helper_37_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1638);
    acc = helper_37_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1639);
    acc = helper_37_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1640);
    acc = helper_37_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1641);
    acc = helper_37_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1642);
    acc = helper_37_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1643);
    acc = helper_37_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1644);
    acc = helper_37_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1645);
    acc = helper_37_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1646);
    acc = helper_37_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1647);
    acc = helper_37_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1648);
    acc = helper_37_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1649);
    acc = helper_37_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1650);
    acc = helper_37_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1651);
    acc = helper_37_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1652);
    acc = helper_37_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1653);
    acc = helper_37_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1654);
    acc = helper_37_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1655);
    acc = helper_37_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1656);
    acc = helper_37_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1657);
    acc = helper_37_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1658);
    acc = helper_37_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1659);
    acc = helper_37_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1660);
    acc = helper_37_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1661);
    acc = helper_37_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1662);
    acc = helper_37_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1663);
    acc = helper_37_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1664);
    acc
}

pub fn helper_37_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(37);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1147)
}

pub fn helper_37_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(38);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1148)
}

pub fn helper_37_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(39);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1149)
}

pub fn helper_37_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(40);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1150)
}

pub fn helper_37_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(41);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1151)
}

pub fn helper_37_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(42);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1152)
}

pub fn helper_37_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(43);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1153)
}

pub fn helper_37_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(44);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1154)
}

pub fn helper_37_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(45);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1155)
}

pub fn helper_37_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(46);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1156)
}

pub fn helper_37_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(47);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1157)
}

pub fn helper_37_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(48);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1158)
}

pub fn helper_37_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(49);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1159)
}

pub fn helper_37_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(50);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1160)
}

pub fn helper_37_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(51);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1161)
}

pub fn helper_37_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(52);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1162)
}

pub fn helper_37_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(53);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1163)
}

pub fn helper_37_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(54);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1164)
}

pub fn helper_37_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(55);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1165)
}

pub fn helper_37_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(56);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1166)
}

pub fn helper_37_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(57);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1167)
}

pub fn helper_37_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(58);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1168)
}

pub fn helper_37_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(59);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1169)
}

pub fn helper_37_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(60);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1170)
}

pub fn helper_37_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(61);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1171)
}

pub fn helper_37_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(62);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1172)
}

pub fn helper_37_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(63);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1173)
}

pub fn helper_37_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(64);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1174)
}

pub fn helper_37_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(65);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1175)
}

pub fn helper_37_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(66);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1176)
}

pub fn helper_37_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(67);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1177)
}

pub fn helper_37_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(68);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1178)
}

pub fn helper_37_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(69);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1179)
}

pub fn helper_37_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(70);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1180)
}

pub fn helper_37_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(71);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1181)
}

pub fn helper_37_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(72);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1182)
}
