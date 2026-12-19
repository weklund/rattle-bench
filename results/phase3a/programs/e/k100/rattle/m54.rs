pub fn mix_54(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(71);
    acc = helper_54_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1918);
    acc = helper_54_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1919);
    acc = helper_54_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1920);
    acc = helper_54_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1921);
    acc = helper_54_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1922);
    acc = helper_54_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1923);
    acc = helper_54_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1924);
    acc = helper_54_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1925);
    acc = helper_54_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1926);
    acc = helper_54_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1927);
    acc = helper_54_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1928);
    acc = helper_54_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1929);
    acc = helper_54_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1930);
    acc = helper_54_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1931);
    acc = helper_54_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1932);
    acc = helper_54_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1933);
    acc = helper_54_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1934);
    acc = helper_54_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1935);
    acc = helper_54_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1936);
    acc = helper_54_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1937);
    acc = helper_54_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1938);
    acc = helper_54_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1939);
    acc = helper_54_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1940);
    acc = helper_54_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1941);
    acc = helper_54_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1942);
    acc = helper_54_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1943);
    acc = helper_54_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1944);
    acc = helper_54_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1945);
    acc = helper_54_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1946);
    acc = helper_54_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1947);
    acc = helper_54_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1948);
    acc = helper_54_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1949);
    acc = helper_54_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1950);
    acc = helper_54_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1951);
    acc = helper_54_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1952);
    acc = helper_54_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1953);
    acc
}

pub fn helper_54_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(54);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1674)
}

pub fn helper_54_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(55);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1675)
}

pub fn helper_54_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(56);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1676)
}

pub fn helper_54_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(57);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1677)
}

pub fn helper_54_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(58);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1678)
}

pub fn helper_54_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(59);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1679)
}

pub fn helper_54_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(60);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1680)
}

pub fn helper_54_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(61);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1681)
}

pub fn helper_54_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(62);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1682)
}

pub fn helper_54_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(63);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1683)
}

pub fn helper_54_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(64);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1684)
}

pub fn helper_54_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(65);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1685)
}

pub fn helper_54_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(66);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1686)
}

pub fn helper_54_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(67);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1687)
}

pub fn helper_54_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(68);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1688)
}

pub fn helper_54_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(69);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1689)
}

pub fn helper_54_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(70);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1690)
}

pub fn helper_54_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(71);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1691)
}

pub fn helper_54_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(72);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1692)
}

pub fn helper_54_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(73);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1693)
}

pub fn helper_54_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(74);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1694)
}

pub fn helper_54_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(75);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1695)
}

pub fn helper_54_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(76);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1696)
}

pub fn helper_54_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(77);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1697)
}

pub fn helper_54_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(78);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1698)
}

pub fn helper_54_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(79);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1699)
}

pub fn helper_54_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(80);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1700)
}

pub fn helper_54_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(81);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1701)
}

pub fn helper_54_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(82);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1702)
}

pub fn helper_54_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(83);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1703)
}

pub fn helper_54_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(84);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1704)
}

pub fn helper_54_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(85);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1705)
}

pub fn helper_54_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(86);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1706)
}

pub fn helper_54_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(87);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1707)
}

pub fn helper_54_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(88);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1708)
}

pub fn helper_54_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(89);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1709)
}
