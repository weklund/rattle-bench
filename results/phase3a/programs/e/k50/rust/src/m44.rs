pub fn mix_44(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(61);
    acc = helper_44_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1748);
    acc = helper_44_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1749);
    acc = helper_44_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1750);
    acc = helper_44_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1751);
    acc = helper_44_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1752);
    acc = helper_44_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1753);
    acc = helper_44_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1754);
    acc = helper_44_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1755);
    acc = helper_44_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1756);
    acc = helper_44_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1757);
    acc = helper_44_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1758);
    acc = helper_44_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1759);
    acc = helper_44_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1760);
    acc = helper_44_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1761);
    acc = helper_44_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1762);
    acc = helper_44_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1763);
    acc = helper_44_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1764);
    acc = helper_44_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1765);
    acc = helper_44_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1766);
    acc = helper_44_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1767);
    acc = helper_44_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1768);
    acc = helper_44_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1769);
    acc = helper_44_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1770);
    acc = helper_44_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1771);
    acc = helper_44_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1772);
    acc = helper_44_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1773);
    acc = helper_44_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1774);
    acc = helper_44_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1775);
    acc = helper_44_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1776);
    acc = helper_44_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1777);
    acc = helper_44_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1778);
    acc = helper_44_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1779);
    acc = helper_44_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1780);
    acc = helper_44_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1781);
    acc = helper_44_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1782);
    acc = helper_44_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1783);
    acc
}

pub fn helper_44_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(44);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1364)
}

pub fn helper_44_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(45);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1365)
}

pub fn helper_44_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(46);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1366)
}

pub fn helper_44_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(47);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1367)
}

pub fn helper_44_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(48);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1368)
}

pub fn helper_44_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(49);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1369)
}

pub fn helper_44_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(50);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1370)
}

pub fn helper_44_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(51);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1371)
}

pub fn helper_44_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(52);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1372)
}

pub fn helper_44_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(53);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1373)
}

pub fn helper_44_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(54);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1374)
}

pub fn helper_44_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(55);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1375)
}

pub fn helper_44_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(56);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1376)
}

pub fn helper_44_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(57);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1377)
}

pub fn helper_44_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(58);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1378)
}

pub fn helper_44_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(59);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1379)
}

pub fn helper_44_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(60);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1380)
}

pub fn helper_44_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(61);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1381)
}

pub fn helper_44_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(62);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1382)
}

pub fn helper_44_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(63);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1383)
}

pub fn helper_44_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(64);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1384)
}

pub fn helper_44_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(65);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1385)
}

pub fn helper_44_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(66);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1386)
}

pub fn helper_44_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(67);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1387)
}

pub fn helper_44_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(68);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1388)
}

pub fn helper_44_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(69);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1389)
}

pub fn helper_44_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(70);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1390)
}

pub fn helper_44_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(71);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1391)
}

pub fn helper_44_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(72);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1392)
}

pub fn helper_44_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(73);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1393)
}

pub fn helper_44_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(74);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1394)
}

pub fn helper_44_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(75);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1395)
}

pub fn helper_44_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(76);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1396)
}

pub fn helper_44_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(77);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1397)
}

pub fn helper_44_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(78);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1398)
}

pub fn helper_44_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(79);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1399)
}
