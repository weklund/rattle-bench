pub fn mix_46(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(63);
    acc = helper_46_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1782);
    acc = helper_46_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1783);
    acc = helper_46_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1784);
    acc = helper_46_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1785);
    acc = helper_46_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1786);
    acc = helper_46_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1787);
    acc = helper_46_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1788);
    acc = helper_46_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1789);
    acc = helper_46_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1790);
    acc = helper_46_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1791);
    acc = helper_46_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1792);
    acc = helper_46_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1793);
    acc = helper_46_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1794);
    acc = helper_46_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1795);
    acc = helper_46_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1796);
    acc = helper_46_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1797);
    acc = helper_46_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1798);
    acc = helper_46_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1799);
    acc = helper_46_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1800);
    acc = helper_46_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1801);
    acc = helper_46_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1802);
    acc = helper_46_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1803);
    acc = helper_46_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1804);
    acc = helper_46_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1805);
    acc = helper_46_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1806);
    acc = helper_46_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1807);
    acc = helper_46_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1808);
    acc = helper_46_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1809);
    acc = helper_46_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1810);
    acc = helper_46_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1811);
    acc = helper_46_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1812);
    acc = helper_46_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1813);
    acc = helper_46_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1814);
    acc = helper_46_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1815);
    acc = helper_46_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1816);
    acc = helper_46_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1817);
    acc
}

pub fn helper_46_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(46);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1426)
}

pub fn helper_46_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(47);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1427)
}

pub fn helper_46_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(48);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1428)
}

pub fn helper_46_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(49);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1429)
}

pub fn helper_46_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(50);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1430)
}

pub fn helper_46_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(51);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1431)
}

pub fn helper_46_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(52);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1432)
}

pub fn helper_46_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(53);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1433)
}

pub fn helper_46_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(54);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1434)
}

pub fn helper_46_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(55);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1435)
}

pub fn helper_46_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(56);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1436)
}

pub fn helper_46_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(57);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1437)
}

pub fn helper_46_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(58);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1438)
}

pub fn helper_46_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(59);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1439)
}

pub fn helper_46_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(60);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1440)
}

pub fn helper_46_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(61);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1441)
}

pub fn helper_46_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(62);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1442)
}

pub fn helper_46_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(63);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1443)
}

pub fn helper_46_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(64);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1444)
}

pub fn helper_46_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(65);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1445)
}

pub fn helper_46_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(66);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1446)
}

pub fn helper_46_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(67);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1447)
}

pub fn helper_46_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(68);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1448)
}

pub fn helper_46_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(69);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1449)
}

pub fn helper_46_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(70);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1450)
}

pub fn helper_46_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(71);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1451)
}

pub fn helper_46_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(72);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1452)
}

pub fn helper_46_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(73);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1453)
}

pub fn helper_46_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(74);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1454)
}

pub fn helper_46_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(75);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1455)
}

pub fn helper_46_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(76);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1456)
}

pub fn helper_46_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(77);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1457)
}

pub fn helper_46_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(78);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1458)
}

pub fn helper_46_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(79);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1459)
}

pub fn helper_46_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(80);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1460)
}

pub fn helper_46_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(81);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1461)
}
