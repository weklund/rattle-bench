pub fn mix_50(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(67);
    acc = helper_50_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1850);
    acc = helper_50_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1851);
    acc = helper_50_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1852);
    acc = helper_50_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1853);
    acc = helper_50_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1854);
    acc = helper_50_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1855);
    acc = helper_50_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1856);
    acc = helper_50_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1857);
    acc = helper_50_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1858);
    acc = helper_50_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1859);
    acc = helper_50_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1860);
    acc = helper_50_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1861);
    acc = helper_50_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1862);
    acc = helper_50_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1863);
    acc = helper_50_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1864);
    acc = helper_50_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1865);
    acc = helper_50_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1866);
    acc = helper_50_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1867);
    acc = helper_50_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1868);
    acc = helper_50_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1869);
    acc = helper_50_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1870);
    acc = helper_50_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1871);
    acc = helper_50_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1872);
    acc = helper_50_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1873);
    acc = helper_50_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1874);
    acc = helper_50_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1875);
    acc = helper_50_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1876);
    acc = helper_50_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1877);
    acc = helper_50_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1878);
    acc = helper_50_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1879);
    acc = helper_50_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1880);
    acc = helper_50_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1881);
    acc = helper_50_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1882);
    acc = helper_50_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1883);
    acc = helper_50_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1884);
    acc = helper_50_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1885);
    acc
}

pub fn helper_50_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(50);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1550)
}

pub fn helper_50_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(51);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1551)
}

pub fn helper_50_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(52);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1552)
}

pub fn helper_50_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(53);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1553)
}

pub fn helper_50_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(54);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1554)
}

pub fn helper_50_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(55);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1555)
}

pub fn helper_50_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(56);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1556)
}

pub fn helper_50_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(57);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1557)
}

pub fn helper_50_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(58);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1558)
}

pub fn helper_50_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(59);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1559)
}

pub fn helper_50_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(60);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1560)
}

pub fn helper_50_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(61);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1561)
}

pub fn helper_50_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(62);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1562)
}

pub fn helper_50_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(63);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1563)
}

pub fn helper_50_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(64);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1564)
}

pub fn helper_50_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(65);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1565)
}

pub fn helper_50_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(66);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1566)
}

pub fn helper_50_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(67);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1567)
}

pub fn helper_50_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(68);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1568)
}

pub fn helper_50_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(69);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1569)
}

pub fn helper_50_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(70);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1570)
}

pub fn helper_50_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(71);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1571)
}

pub fn helper_50_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(72);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1572)
}

pub fn helper_50_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(73);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1573)
}

pub fn helper_50_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(74);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1574)
}

pub fn helper_50_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(75);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1575)
}

pub fn helper_50_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(76);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1576)
}

pub fn helper_50_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(77);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1577)
}

pub fn helper_50_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(78);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1578)
}

pub fn helper_50_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(79);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1579)
}

pub fn helper_50_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(80);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1580)
}

pub fn helper_50_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(81);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1581)
}

pub fn helper_50_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(82);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1582)
}

pub fn helper_50_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(83);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1583)
}

pub fn helper_50_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(84);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1584)
}

pub fn helper_50_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(85);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1585)
}
