pub fn mix_39(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(56);
    acc = helper_39_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1663);
    acc = helper_39_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1664);
    acc = helper_39_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1665);
    acc = helper_39_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1666);
    acc = helper_39_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1667);
    acc = helper_39_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1668);
    acc = helper_39_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1669);
    acc = helper_39_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1670);
    acc = helper_39_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1671);
    acc = helper_39_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1672);
    acc = helper_39_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1673);
    acc = helper_39_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1674);
    acc = helper_39_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1675);
    acc = helper_39_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1676);
    acc = helper_39_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1677);
    acc = helper_39_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1678);
    acc = helper_39_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1679);
    acc = helper_39_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1680);
    acc = helper_39_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1681);
    acc = helper_39_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1682);
    acc = helper_39_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1683);
    acc = helper_39_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1684);
    acc = helper_39_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1685);
    acc = helper_39_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1686);
    acc = helper_39_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1687);
    acc = helper_39_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1688);
    acc = helper_39_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1689);
    acc = helper_39_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1690);
    acc = helper_39_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1691);
    acc = helper_39_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1692);
    acc = helper_39_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1693);
    acc = helper_39_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1694);
    acc = helper_39_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1695);
    acc = helper_39_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1696);
    acc = helper_39_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1697);
    acc = helper_39_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1698);
    acc
}

pub fn helper_39_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(39);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1209)
}

pub fn helper_39_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(40);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1210)
}

pub fn helper_39_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(41);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1211)
}

pub fn helper_39_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(42);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1212)
}

pub fn helper_39_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(43);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1213)
}

pub fn helper_39_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(44);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1214)
}

pub fn helper_39_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(45);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1215)
}

pub fn helper_39_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(46);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1216)
}

pub fn helper_39_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(47);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1217)
}

pub fn helper_39_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(48);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1218)
}

pub fn helper_39_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(49);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1219)
}

pub fn helper_39_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(50);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1220)
}

pub fn helper_39_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(51);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1221)
}

pub fn helper_39_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(52);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1222)
}

pub fn helper_39_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(53);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1223)
}

pub fn helper_39_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(54);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1224)
}

pub fn helper_39_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(55);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1225)
}

pub fn helper_39_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(56);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1226)
}

pub fn helper_39_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(57);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1227)
}

pub fn helper_39_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(58);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1228)
}

pub fn helper_39_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(59);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1229)
}

pub fn helper_39_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(60);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1230)
}

pub fn helper_39_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(61);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1231)
}

pub fn helper_39_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(62);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1232)
}

pub fn helper_39_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(63);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1233)
}

pub fn helper_39_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(64);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1234)
}

pub fn helper_39_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(65);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1235)
}

pub fn helper_39_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(66);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1236)
}

pub fn helper_39_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(67);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1237)
}

pub fn helper_39_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(68);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1238)
}

pub fn helper_39_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(69);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1239)
}

pub fn helper_39_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(70);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1240)
}

pub fn helper_39_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(71);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1241)
}

pub fn helper_39_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(72);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1242)
}

pub fn helper_39_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(73);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1243)
}

pub fn helper_39_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(74);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1244)
}
