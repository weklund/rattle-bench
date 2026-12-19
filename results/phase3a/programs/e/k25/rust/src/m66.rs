pub fn mix_66(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(83);
    acc = helper_66_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2122);
    acc = helper_66_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2123);
    acc = helper_66_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2124);
    acc = helper_66_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2125);
    acc = helper_66_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2126);
    acc = helper_66_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2127);
    acc = helper_66_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2128);
    acc = helper_66_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2129);
    acc = helper_66_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2130);
    acc = helper_66_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2131);
    acc = helper_66_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2132);
    acc = helper_66_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2133);
    acc = helper_66_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2134);
    acc = helper_66_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2135);
    acc = helper_66_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2136);
    acc = helper_66_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2137);
    acc = helper_66_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2138);
    acc = helper_66_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2139);
    acc = helper_66_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2140);
    acc = helper_66_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2141);
    acc = helper_66_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2142);
    acc = helper_66_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2143);
    acc = helper_66_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2144);
    acc = helper_66_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2145);
    acc = helper_66_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2146);
    acc = helper_66_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2147);
    acc = helper_66_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2148);
    acc = helper_66_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2149);
    acc = helper_66_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2150);
    acc = helper_66_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2151);
    acc = helper_66_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2152);
    acc = helper_66_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2153);
    acc = helper_66_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2154);
    acc = helper_66_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2155);
    acc = helper_66_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2156);
    acc = helper_66_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2157);
    acc
}

pub fn helper_66_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(66);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2046)
}

pub fn helper_66_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(67);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2047)
}

pub fn helper_66_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(68);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2048)
}

pub fn helper_66_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(69);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2049)
}

pub fn helper_66_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(70);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2050)
}

pub fn helper_66_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(71);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2051)
}

pub fn helper_66_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(72);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2052)
}

pub fn helper_66_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(73);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2053)
}

pub fn helper_66_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(74);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2054)
}

pub fn helper_66_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(75);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2055)
}

pub fn helper_66_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(76);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2056)
}

pub fn helper_66_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(77);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2057)
}

pub fn helper_66_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(78);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2058)
}

pub fn helper_66_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(79);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2059)
}

pub fn helper_66_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(80);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2060)
}

pub fn helper_66_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(81);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2061)
}

pub fn helper_66_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(82);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2062)
}

pub fn helper_66_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(83);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2063)
}

pub fn helper_66_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(84);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2064)
}

pub fn helper_66_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(85);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2065)
}

pub fn helper_66_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(86);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2066)
}

pub fn helper_66_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(87);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2067)
}

pub fn helper_66_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(88);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2068)
}

pub fn helper_66_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(89);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2069)
}

pub fn helper_66_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(90);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2070)
}

pub fn helper_66_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(91);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2071)
}

pub fn helper_66_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(92);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2072)
}

pub fn helper_66_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(93);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2073)
}

pub fn helper_66_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(94);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2074)
}

pub fn helper_66_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(95);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2075)
}

pub fn helper_66_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(96);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2076)
}

pub fn helper_66_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(97);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2077)
}

pub fn helper_66_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(98);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2078)
}

pub fn helper_66_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(99);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2079)
}

pub fn helper_66_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(100);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2080)
}

pub fn helper_66_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(101);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2081)
}
