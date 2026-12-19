pub fn mix_59(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(76);
    acc = helper_59_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2003);
    acc = helper_59_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2004);
    acc = helper_59_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2005);
    acc = helper_59_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2006);
    acc = helper_59_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2007);
    acc = helper_59_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2008);
    acc = helper_59_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2009);
    acc = helper_59_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2010);
    acc = helper_59_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2011);
    acc = helper_59_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2012);
    acc = helper_59_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2013);
    acc = helper_59_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2014);
    acc = helper_59_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2015);
    acc = helper_59_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2016);
    acc = helper_59_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2017);
    acc = helper_59_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2018);
    acc = helper_59_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2019);
    acc = helper_59_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2020);
    acc = helper_59_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2021);
    acc = helper_59_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2022);
    acc = helper_59_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2023);
    acc = helper_59_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2024);
    acc = helper_59_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2025);
    acc = helper_59_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2026);
    acc = helper_59_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2027);
    acc = helper_59_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2028);
    acc = helper_59_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2029);
    acc = helper_59_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2030);
    acc = helper_59_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2031);
    acc = helper_59_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2032);
    acc = helper_59_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2033);
    acc = helper_59_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2034);
    acc = helper_59_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2035);
    acc = helper_59_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2036);
    acc = helper_59_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2037);
    acc = helper_59_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2038);
    acc
}

pub fn helper_59_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(59);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1829)
}

pub fn helper_59_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(60);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1830)
}

pub fn helper_59_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(61);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1831)
}

pub fn helper_59_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(62);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1832)
}

pub fn helper_59_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(63);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1833)
}

pub fn helper_59_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(64);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1834)
}

pub fn helper_59_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(65);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1835)
}

pub fn helper_59_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(66);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1836)
}

pub fn helper_59_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(67);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1837)
}

pub fn helper_59_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(68);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1838)
}

pub fn helper_59_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(69);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1839)
}

pub fn helper_59_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(70);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1840)
}

pub fn helper_59_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(71);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1841)
}

pub fn helper_59_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(72);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1842)
}

pub fn helper_59_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(73);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1843)
}

pub fn helper_59_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(74);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1844)
}

pub fn helper_59_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(75);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1845)
}

pub fn helper_59_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(76);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1846)
}

pub fn helper_59_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(77);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1847)
}

pub fn helper_59_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(78);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1848)
}

pub fn helper_59_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(79);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1849)
}

pub fn helper_59_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(80);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1850)
}

pub fn helper_59_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(81);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1851)
}

pub fn helper_59_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(82);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1852)
}

pub fn helper_59_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(83);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1853)
}

pub fn helper_59_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(84);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1854)
}

pub fn helper_59_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(85);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1855)
}

pub fn helper_59_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(86);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1856)
}

pub fn helper_59_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(87);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1857)
}

pub fn helper_59_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(88);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1858)
}

pub fn helper_59_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(89);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1859)
}

pub fn helper_59_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(90);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1860)
}

pub fn helper_59_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(91);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1861)
}

pub fn helper_59_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(92);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1862)
}

pub fn helper_59_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(93);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1863)
}

pub fn helper_59_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(94);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1864)
}
