pub fn mix_55(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(72);
    acc = helper_55_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1935);
    acc = helper_55_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1936);
    acc = helper_55_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1937);
    acc = helper_55_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1938);
    acc = helper_55_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1939);
    acc = helper_55_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1940);
    acc = helper_55_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1941);
    acc = helper_55_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1942);
    acc = helper_55_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1943);
    acc = helper_55_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1944);
    acc = helper_55_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1945);
    acc = helper_55_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1946);
    acc = helper_55_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1947);
    acc = helper_55_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1948);
    acc = helper_55_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1949);
    acc = helper_55_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1950);
    acc = helper_55_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1951);
    acc = helper_55_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1952);
    acc = helper_55_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1953);
    acc = helper_55_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1954);
    acc = helper_55_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1955);
    acc = helper_55_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1956);
    acc = helper_55_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1957);
    acc = helper_55_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1958);
    acc = helper_55_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1959);
    acc = helper_55_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1960);
    acc = helper_55_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1961);
    acc = helper_55_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1962);
    acc = helper_55_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1963);
    acc = helper_55_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1964);
    acc = helper_55_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1965);
    acc = helper_55_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1966);
    acc = helper_55_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1967);
    acc = helper_55_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1968);
    acc = helper_55_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1969);
    acc = helper_55_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1970);
    acc
}

pub fn helper_55_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(55);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1705)
}

pub fn helper_55_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(56);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1706)
}

pub fn helper_55_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(57);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1707)
}

pub fn helper_55_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(58);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1708)
}

pub fn helper_55_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(59);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1709)
}

pub fn helper_55_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(60);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1710)
}

pub fn helper_55_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(61);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1711)
}

pub fn helper_55_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(62);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1712)
}

pub fn helper_55_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(63);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1713)
}

pub fn helper_55_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(64);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1714)
}

pub fn helper_55_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(65);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1715)
}

pub fn helper_55_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(66);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1716)
}

pub fn helper_55_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(67);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1717)
}

pub fn helper_55_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(68);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1718)
}

pub fn helper_55_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(69);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1719)
}

pub fn helper_55_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(70);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1720)
}

pub fn helper_55_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(71);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1721)
}

pub fn helper_55_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(72);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1722)
}

pub fn helper_55_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(73);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1723)
}

pub fn helper_55_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(74);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1724)
}

pub fn helper_55_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(75);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1725)
}

pub fn helper_55_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(76);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1726)
}

pub fn helper_55_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(77);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1727)
}

pub fn helper_55_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(78);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1728)
}

pub fn helper_55_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(79);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1729)
}

pub fn helper_55_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(80);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1730)
}

pub fn helper_55_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(81);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1731)
}

pub fn helper_55_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(82);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1732)
}

pub fn helper_55_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(83);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1733)
}

pub fn helper_55_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(84);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1734)
}

pub fn helper_55_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(85);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1735)
}

pub fn helper_55_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(86);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1736)
}

pub fn helper_55_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(87);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1737)
}

pub fn helper_55_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(88);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1738)
}

pub fn helper_55_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(89);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1739)
}

pub fn helper_55_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(90);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1740)
}
