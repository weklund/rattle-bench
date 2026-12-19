pub fn mix_40(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(57);
    acc = helper_40_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1680);
    acc = helper_40_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1681);
    acc = helper_40_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1682);
    acc = helper_40_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1683);
    acc = helper_40_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1684);
    acc = helper_40_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1685);
    acc = helper_40_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1686);
    acc = helper_40_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1687);
    acc = helper_40_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1688);
    acc = helper_40_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1689);
    acc = helper_40_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1690);
    acc = helper_40_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1691);
    acc = helper_40_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1692);
    acc = helper_40_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1693);
    acc = helper_40_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1694);
    acc = helper_40_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1695);
    acc = helper_40_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1696);
    acc = helper_40_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1697);
    acc = helper_40_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1698);
    acc = helper_40_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1699);
    acc = helper_40_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1700);
    acc = helper_40_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1701);
    acc = helper_40_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1702);
    acc = helper_40_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1703);
    acc = helper_40_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1704);
    acc = helper_40_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1705);
    acc = helper_40_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1706);
    acc = helper_40_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1707);
    acc = helper_40_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1708);
    acc = helper_40_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1709);
    acc = helper_40_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1710);
    acc = helper_40_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1711);
    acc = helper_40_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1712);
    acc = helper_40_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1713);
    acc = helper_40_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1714);
    acc = helper_40_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1715);
    acc
}

pub fn helper_40_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(40);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1240)
}

pub fn helper_40_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(41);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1241)
}

pub fn helper_40_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(42);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1242)
}

pub fn helper_40_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(43);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1243)
}

pub fn helper_40_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(44);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1244)
}

pub fn helper_40_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(45);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1245)
}

pub fn helper_40_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(46);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1246)
}

pub fn helper_40_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(47);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1247)
}

pub fn helper_40_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(48);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1248)
}

pub fn helper_40_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(49);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1249)
}

pub fn helper_40_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(50);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1250)
}

pub fn helper_40_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(51);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1251)
}

pub fn helper_40_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(52);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1252)
}

pub fn helper_40_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(53);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1253)
}

pub fn helper_40_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(54);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1254)
}

pub fn helper_40_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(55);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1255)
}

pub fn helper_40_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(56);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1256)
}

pub fn helper_40_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(57);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1257)
}

pub fn helper_40_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(58);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1258)
}

pub fn helper_40_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(59);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1259)
}

pub fn helper_40_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(60);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1260)
}

pub fn helper_40_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(61);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1261)
}

pub fn helper_40_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(62);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1262)
}

pub fn helper_40_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(63);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1263)
}

pub fn helper_40_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(64);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1264)
}

pub fn helper_40_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(65);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1265)
}

pub fn helper_40_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(66);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1266)
}

pub fn helper_40_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(67);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1267)
}

pub fn helper_40_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(68);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1268)
}

pub fn helper_40_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(69);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1269)
}

pub fn helper_40_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(70);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1270)
}

pub fn helper_40_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(71);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1271)
}

pub fn helper_40_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(72);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1272)
}

pub fn helper_40_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(73);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1273)
}

pub fn helper_40_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(74);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1274)
}

pub fn helper_40_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(75);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1275)
}
