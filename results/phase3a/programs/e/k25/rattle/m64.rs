pub fn mix_64(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(81);
    acc = helper_64_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2088);
    acc = helper_64_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2089);
    acc = helper_64_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2090);
    acc = helper_64_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2091);
    acc = helper_64_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2092);
    acc = helper_64_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2093);
    acc = helper_64_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2094);
    acc = helper_64_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2095);
    acc = helper_64_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2096);
    acc = helper_64_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2097);
    acc = helper_64_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2098);
    acc = helper_64_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2099);
    acc = helper_64_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2100);
    acc = helper_64_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2101);
    acc = helper_64_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2102);
    acc = helper_64_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2103);
    acc = helper_64_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2104);
    acc = helper_64_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2105);
    acc = helper_64_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2106);
    acc = helper_64_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2107);
    acc = helper_64_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2108);
    acc = helper_64_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2109);
    acc = helper_64_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2110);
    acc = helper_64_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2111);
    acc = helper_64_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2112);
    acc = helper_64_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2113);
    acc = helper_64_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2114);
    acc = helper_64_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2115);
    acc = helper_64_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2116);
    acc = helper_64_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2117);
    acc = helper_64_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2118);
    acc = helper_64_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2119);
    acc = helper_64_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2120);
    acc = helper_64_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2121);
    acc = helper_64_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2122);
    acc = helper_64_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2123);
    acc
}

pub fn helper_64_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(64);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1984)
}

pub fn helper_64_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(65);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1985)
}

pub fn helper_64_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(66);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 1986)
}

pub fn helper_64_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(67);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 1987)
}

pub fn helper_64_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(68);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 1988)
}

pub fn helper_64_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(69);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 1989)
}

pub fn helper_64_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(70);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 1990)
}

pub fn helper_64_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(71);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 1991)
}

pub fn helper_64_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(72);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 1992)
}

pub fn helper_64_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(73);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 1993)
}

pub fn helper_64_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(74);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 1994)
}

pub fn helper_64_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(75);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 1995)
}

pub fn helper_64_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(76);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 1996)
}

pub fn helper_64_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(77);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 1997)
}

pub fn helper_64_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(78);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 1998)
}

pub fn helper_64_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(79);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 1999)
}

pub fn helper_64_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(80);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2000)
}

pub fn helper_64_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(81);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2001)
}

pub fn helper_64_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(82);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2002)
}

pub fn helper_64_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(83);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2003)
}

pub fn helper_64_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(84);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2004)
}

pub fn helper_64_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(85);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2005)
}

pub fn helper_64_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(86);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2006)
}

pub fn helper_64_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(87);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2007)
}

pub fn helper_64_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(88);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2008)
}

pub fn helper_64_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(89);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2009)
}

pub fn helper_64_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(90);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2010)
}

pub fn helper_64_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(91);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2011)
}

pub fn helper_64_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(92);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2012)
}

pub fn helper_64_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(93);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2013)
}

pub fn helper_64_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(94);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2014)
}

pub fn helper_64_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(95);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2015)
}

pub fn helper_64_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(96);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2016)
}

pub fn helper_64_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(97);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2017)
}

pub fn helper_64_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(98);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2018)
}

pub fn helper_64_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(99);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2019)
}
