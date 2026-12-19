pub fn mix_51(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(68);
    acc = helper_51_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1867);
    acc = helper_51_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1868);
    acc = helper_51_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1869);
    acc = helper_51_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1870);
    acc = helper_51_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1871);
    acc = helper_51_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1872);
    acc = helper_51_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1873);
    acc = helper_51_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1874);
    acc = helper_51_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1875);
    acc = helper_51_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1876);
    acc = helper_51_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1877);
    acc = helper_51_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1878);
    acc = helper_51_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1879);
    acc = helper_51_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1880);
    acc = helper_51_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1881);
    acc = helper_51_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1882);
    acc = helper_51_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1883);
    acc = helper_51_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1884);
    acc = helper_51_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1885);
    acc = helper_51_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1886);
    acc = helper_51_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1887);
    acc = helper_51_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1888);
    acc = helper_51_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1889);
    acc = helper_51_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1890);
    acc = helper_51_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1891);
    acc = helper_51_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1892);
    acc = helper_51_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1893);
    acc = helper_51_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1894);
    acc = helper_51_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1895);
    acc = helper_51_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1896);
    acc = helper_51_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1897);
    acc = helper_51_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1898);
    acc = helper_51_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1899);
    acc = helper_51_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1900);
    acc = helper_51_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1901);
    acc = helper_51_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1902);
    acc
}

pub fn helper_51_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(51);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1581)
}

pub fn helper_51_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(52);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1582)
}

pub fn helper_51_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(53);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1583)
}

pub fn helper_51_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(54);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1584)
}

pub fn helper_51_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(55);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1585)
}

pub fn helper_51_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(56);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1586)
}

pub fn helper_51_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(57);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1587)
}

pub fn helper_51_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(58);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1588)
}

pub fn helper_51_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(59);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1589)
}

pub fn helper_51_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(60);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1590)
}

pub fn helper_51_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(61);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1591)
}

pub fn helper_51_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(62);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1592)
}

pub fn helper_51_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(63);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1593)
}

pub fn helper_51_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(64);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1594)
}

pub fn helper_51_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(65);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1595)
}

pub fn helper_51_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(66);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1596)
}

pub fn helper_51_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(67);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1597)
}

pub fn helper_51_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(68);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1598)
}

pub fn helper_51_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(69);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1599)
}

pub fn helper_51_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(70);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1600)
}

pub fn helper_51_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(71);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1601)
}

pub fn helper_51_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(72);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1602)
}

pub fn helper_51_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(73);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1603)
}

pub fn helper_51_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(74);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1604)
}

pub fn helper_51_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(75);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1605)
}

pub fn helper_51_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(76);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1606)
}

pub fn helper_51_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(77);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1607)
}

pub fn helper_51_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(78);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1608)
}

pub fn helper_51_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(79);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1609)
}

pub fn helper_51_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(80);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1610)
}

pub fn helper_51_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(81);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1611)
}

pub fn helper_51_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(82);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1612)
}

pub fn helper_51_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(83);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1613)
}

pub fn helper_51_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(84);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1614)
}

pub fn helper_51_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(85);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1615)
}

pub fn helper_51_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(86);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1616)
}
