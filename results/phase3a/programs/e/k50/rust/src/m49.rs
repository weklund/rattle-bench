pub fn mix_49(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(66);
    acc = helper_49_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1833);
    acc = helper_49_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1834);
    acc = helper_49_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1835);
    acc = helper_49_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1836);
    acc = helper_49_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1837);
    acc = helper_49_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1838);
    acc = helper_49_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1839);
    acc = helper_49_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1840);
    acc = helper_49_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1841);
    acc = helper_49_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1842);
    acc = helper_49_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1843);
    acc = helper_49_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1844);
    acc = helper_49_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1845);
    acc = helper_49_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1846);
    acc = helper_49_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1847);
    acc = helper_49_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1848);
    acc = helper_49_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1849);
    acc = helper_49_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1850);
    acc = helper_49_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1851);
    acc = helper_49_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1852);
    acc = helper_49_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1853);
    acc = helper_49_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1854);
    acc = helper_49_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1855);
    acc = helper_49_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1856);
    acc = helper_49_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1857);
    acc = helper_49_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1858);
    acc = helper_49_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1859);
    acc = helper_49_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1860);
    acc = helper_49_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1861);
    acc = helper_49_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1862);
    acc = helper_49_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1863);
    acc = helper_49_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1864);
    acc = helper_49_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1865);
    acc = helper_49_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1866);
    acc = helper_49_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1867);
    acc = helper_49_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1868);
    acc
}

pub fn helper_49_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(49);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1519)
}

pub fn helper_49_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(50);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1520)
}

pub fn helper_49_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(51);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1521)
}

pub fn helper_49_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(52);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1522)
}

pub fn helper_49_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(53);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1523)
}

pub fn helper_49_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(54);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1524)
}

pub fn helper_49_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(55);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1525)
}

pub fn helper_49_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(56);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1526)
}

pub fn helper_49_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(57);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1527)
}

pub fn helper_49_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(58);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1528)
}

pub fn helper_49_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(59);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1529)
}

pub fn helper_49_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(60);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1530)
}

pub fn helper_49_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(61);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1531)
}

pub fn helper_49_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(62);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1532)
}

pub fn helper_49_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(63);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1533)
}

pub fn helper_49_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(64);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1534)
}

pub fn helper_49_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(65);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1535)
}

pub fn helper_49_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(66);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1536)
}

pub fn helper_49_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(67);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1537)
}

pub fn helper_49_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(68);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1538)
}

pub fn helper_49_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(69);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1539)
}

pub fn helper_49_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(70);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1540)
}

pub fn helper_49_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(71);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1541)
}

pub fn helper_49_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(72);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1542)
}

pub fn helper_49_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(73);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1543)
}

pub fn helper_49_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(74);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1544)
}

pub fn helper_49_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(75);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1545)
}

pub fn helper_49_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(76);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1546)
}

pub fn helper_49_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(77);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1547)
}

pub fn helper_49_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(78);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1548)
}

pub fn helper_49_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(79);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1549)
}

pub fn helper_49_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(80);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1550)
}

pub fn helper_49_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(81);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1551)
}

pub fn helper_49_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(82);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1552)
}

pub fn helper_49_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(83);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1553)
}

pub fn helper_49_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(84);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1554)
}
