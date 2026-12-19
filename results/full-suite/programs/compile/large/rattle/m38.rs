pub fn mix_38(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(55);
    acc = helper_38_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1646);
    acc = helper_38_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1647);
    acc = helper_38_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1648);
    acc = helper_38_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1649);
    acc = helper_38_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1650);
    acc = helper_38_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1651);
    acc = helper_38_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1652);
    acc = helper_38_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1653);
    acc = helper_38_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1654);
    acc = helper_38_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1655);
    acc = helper_38_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1656);
    acc = helper_38_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1657);
    acc = helper_38_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1658);
    acc = helper_38_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1659);
    acc = helper_38_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1660);
    acc = helper_38_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1661);
    acc = helper_38_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1662);
    acc = helper_38_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1663);
    acc = helper_38_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1664);
    acc = helper_38_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1665);
    acc = helper_38_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1666);
    acc = helper_38_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1667);
    acc = helper_38_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1668);
    acc = helper_38_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1669);
    acc = helper_38_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1670);
    acc = helper_38_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1671);
    acc = helper_38_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1672);
    acc = helper_38_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1673);
    acc = helper_38_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1674);
    acc = helper_38_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1675);
    acc = helper_38_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1676);
    acc = helper_38_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1677);
    acc = helper_38_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1678);
    acc = helper_38_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1679);
    acc = helper_38_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1680);
    acc = helper_38_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1681);
    acc
}

pub fn helper_38_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(38);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1178)
}

pub fn helper_38_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(39);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1179)
}

pub fn helper_38_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(40);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1180)
}

pub fn helper_38_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(41);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1181)
}

pub fn helper_38_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(42);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1182)
}

pub fn helper_38_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(43);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1183)
}

pub fn helper_38_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(44);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1184)
}

pub fn helper_38_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(45);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1185)
}

pub fn helper_38_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(46);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1186)
}

pub fn helper_38_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(47);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1187)
}

pub fn helper_38_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(48);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1188)
}

pub fn helper_38_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(49);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1189)
}

pub fn helper_38_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(50);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1190)
}

pub fn helper_38_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(51);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1191)
}

pub fn helper_38_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(52);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1192)
}

pub fn helper_38_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(53);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1193)
}

pub fn helper_38_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(54);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1194)
}

pub fn helper_38_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(55);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1195)
}

pub fn helper_38_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(56);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1196)
}

pub fn helper_38_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(57);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1197)
}

pub fn helper_38_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(58);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1198)
}

pub fn helper_38_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(59);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1199)
}

pub fn helper_38_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(60);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1200)
}

pub fn helper_38_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(61);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1201)
}

pub fn helper_38_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(62);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1202)
}

pub fn helper_38_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(63);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1203)
}

pub fn helper_38_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(64);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1204)
}

pub fn helper_38_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(65);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1205)
}

pub fn helper_38_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(66);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1206)
}

pub fn helper_38_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(67);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1207)
}

pub fn helper_38_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(68);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1208)
}

pub fn helper_38_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(69);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1209)
}

pub fn helper_38_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(70);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1210)
}

pub fn helper_38_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(71);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1211)
}

pub fn helper_38_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(72);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1212)
}

pub fn helper_38_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(73);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1213)
}
