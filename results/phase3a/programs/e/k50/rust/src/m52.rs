pub fn mix_52(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(69);
    acc = helper_52_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1884);
    acc = helper_52_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1885);
    acc = helper_52_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1886);
    acc = helper_52_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1887);
    acc = helper_52_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1888);
    acc = helper_52_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1889);
    acc = helper_52_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1890);
    acc = helper_52_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1891);
    acc = helper_52_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1892);
    acc = helper_52_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1893);
    acc = helper_52_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1894);
    acc = helper_52_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1895);
    acc = helper_52_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1896);
    acc = helper_52_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1897);
    acc = helper_52_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1898);
    acc = helper_52_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1899);
    acc = helper_52_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1900);
    acc = helper_52_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1901);
    acc = helper_52_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1902);
    acc = helper_52_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1903);
    acc = helper_52_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1904);
    acc = helper_52_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1905);
    acc = helper_52_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1906);
    acc = helper_52_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1907);
    acc = helper_52_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1908);
    acc = helper_52_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1909);
    acc = helper_52_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1910);
    acc = helper_52_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1911);
    acc = helper_52_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1912);
    acc = helper_52_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1913);
    acc = helper_52_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1914);
    acc = helper_52_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1915);
    acc = helper_52_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1916);
    acc = helper_52_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1917);
    acc = helper_52_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1918);
    acc = helper_52_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1919);
    acc
}

pub fn helper_52_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(52);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1612)
}

pub fn helper_52_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(53);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1613)
}

pub fn helper_52_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(54);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1614)
}

pub fn helper_52_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(55);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1615)
}

pub fn helper_52_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(56);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1616)
}

pub fn helper_52_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(57);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1617)
}

pub fn helper_52_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(58);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1618)
}

pub fn helper_52_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(59);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1619)
}

pub fn helper_52_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(60);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1620)
}

pub fn helper_52_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(61);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1621)
}

pub fn helper_52_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(62);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1622)
}

pub fn helper_52_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(63);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1623)
}

pub fn helper_52_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(64);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1624)
}

pub fn helper_52_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(65);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1625)
}

pub fn helper_52_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(66);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1626)
}

pub fn helper_52_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(67);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1627)
}

pub fn helper_52_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(68);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1628)
}

pub fn helper_52_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(69);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1629)
}

pub fn helper_52_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(70);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1630)
}

pub fn helper_52_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(71);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1631)
}

pub fn helper_52_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(72);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1632)
}

pub fn helper_52_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(73);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1633)
}

pub fn helper_52_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(74);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1634)
}

pub fn helper_52_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(75);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1635)
}

pub fn helper_52_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(76);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1636)
}

pub fn helper_52_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(77);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1637)
}

pub fn helper_52_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(78);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1638)
}

pub fn helper_52_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(79);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1639)
}

pub fn helper_52_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(80);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1640)
}

pub fn helper_52_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(81);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1641)
}

pub fn helper_52_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(82);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1642)
}

pub fn helper_52_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(83);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1643)
}

pub fn helper_52_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(84);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1644)
}

pub fn helper_52_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(85);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1645)
}

pub fn helper_52_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(86);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1646)
}

pub fn helper_52_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(87);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1647)
}
