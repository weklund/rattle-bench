pub fn mix_43(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(60);
    acc = helper_43_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1731);
    acc = helper_43_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1732);
    acc = helper_43_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1733);
    acc = helper_43_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1734);
    acc = helper_43_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1735);
    acc = helper_43_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1736);
    acc = helper_43_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1737);
    acc = helper_43_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1738);
    acc = helper_43_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1739);
    acc = helper_43_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1740);
    acc = helper_43_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1741);
    acc = helper_43_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1742);
    acc = helper_43_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1743);
    acc = helper_43_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1744);
    acc = helper_43_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1745);
    acc = helper_43_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1746);
    acc = helper_43_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1747);
    acc = helper_43_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1748);
    acc = helper_43_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1749);
    acc = helper_43_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1750);
    acc = helper_43_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1751);
    acc = helper_43_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1752);
    acc = helper_43_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1753);
    acc = helper_43_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1754);
    acc = helper_43_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1755);
    acc = helper_43_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1756);
    acc = helper_43_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1757);
    acc = helper_43_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1758);
    acc = helper_43_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1759);
    acc = helper_43_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1760);
    acc = helper_43_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1761);
    acc = helper_43_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1762);
    acc = helper_43_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1763);
    acc = helper_43_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1764);
    acc = helper_43_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1765);
    acc = helper_43_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1766);
    acc
}

pub fn helper_43_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(43);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1333)
}

pub fn helper_43_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(44);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1334)
}

pub fn helper_43_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(45);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1335)
}

pub fn helper_43_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(46);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1336)
}

pub fn helper_43_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(47);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1337)
}

pub fn helper_43_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(48);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1338)
}

pub fn helper_43_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(49);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1339)
}

pub fn helper_43_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(50);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1340)
}

pub fn helper_43_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(51);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1341)
}

pub fn helper_43_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(52);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1342)
}

pub fn helper_43_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(53);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1343)
}

pub fn helper_43_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(54);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1344)
}

pub fn helper_43_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(55);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1345)
}

pub fn helper_43_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(56);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1346)
}

pub fn helper_43_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(57);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1347)
}

pub fn helper_43_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(58);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1348)
}

pub fn helper_43_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(59);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1349)
}

pub fn helper_43_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(60);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1350)
}

pub fn helper_43_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(61);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1351)
}

pub fn helper_43_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(62);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1352)
}

pub fn helper_43_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(63);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1353)
}

pub fn helper_43_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(64);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1354)
}

pub fn helper_43_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(65);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1355)
}

pub fn helper_43_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(66);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1356)
}

pub fn helper_43_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(67);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1357)
}

pub fn helper_43_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(68);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1358)
}

pub fn helper_43_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(69);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1359)
}

pub fn helper_43_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(70);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1360)
}

pub fn helper_43_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(71);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1361)
}

pub fn helper_43_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(72);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1362)
}

pub fn helper_43_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(73);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1363)
}

pub fn helper_43_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(74);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1364)
}

pub fn helper_43_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(75);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1365)
}

pub fn helper_43_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(76);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1366)
}

pub fn helper_43_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(77);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1367)
}

pub fn helper_43_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(78);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1368)
}
