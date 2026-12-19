pub fn mix_67(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(84);
    acc = helper_67_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2139);
    acc = helper_67_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2140);
    acc = helper_67_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2141);
    acc = helper_67_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2142);
    acc = helper_67_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2143);
    acc = helper_67_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2144);
    acc = helper_67_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2145);
    acc = helper_67_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2146);
    acc = helper_67_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2147);
    acc = helper_67_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2148);
    acc = helper_67_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2149);
    acc = helper_67_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2150);
    acc = helper_67_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2151);
    acc = helper_67_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2152);
    acc = helper_67_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2153);
    acc = helper_67_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2154);
    acc = helper_67_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2155);
    acc = helper_67_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2156);
    acc = helper_67_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2157);
    acc = helper_67_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2158);
    acc = helper_67_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2159);
    acc = helper_67_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2160);
    acc = helper_67_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2161);
    acc = helper_67_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2162);
    acc = helper_67_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2163);
    acc = helper_67_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2164);
    acc = helper_67_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2165);
    acc = helper_67_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2166);
    acc = helper_67_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2167);
    acc = helper_67_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2168);
    acc = helper_67_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2169);
    acc = helper_67_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2170);
    acc = helper_67_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2171);
    acc = helper_67_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2172);
    acc = helper_67_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2173);
    acc = helper_67_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2174);
    acc
}

pub fn helper_67_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(67);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2077)
}

pub fn helper_67_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(68);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2078)
}

pub fn helper_67_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(69);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2079)
}

pub fn helper_67_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(70);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2080)
}

pub fn helper_67_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(71);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2081)
}

pub fn helper_67_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(72);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2082)
}

pub fn helper_67_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(73);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2083)
}

pub fn helper_67_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(74);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2084)
}

pub fn helper_67_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(75);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2085)
}

pub fn helper_67_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(76);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2086)
}

pub fn helper_67_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(77);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2087)
}

pub fn helper_67_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(78);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2088)
}

pub fn helper_67_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(79);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2089)
}

pub fn helper_67_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(80);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2090)
}

pub fn helper_67_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(81);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2091)
}

pub fn helper_67_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(82);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2092)
}

pub fn helper_67_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(83);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2093)
}

pub fn helper_67_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(84);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2094)
}

pub fn helper_67_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(85);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2095)
}

pub fn helper_67_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(86);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2096)
}

pub fn helper_67_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(87);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2097)
}

pub fn helper_67_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(88);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2098)
}

pub fn helper_67_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(89);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2099)
}

pub fn helper_67_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(90);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2100)
}

pub fn helper_67_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(91);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2101)
}

pub fn helper_67_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(92);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2102)
}

pub fn helper_67_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(93);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2103)
}

pub fn helper_67_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(94);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2104)
}

pub fn helper_67_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(95);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2105)
}

pub fn helper_67_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(96);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2106)
}

pub fn helper_67_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(97);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2107)
}

pub fn helper_67_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(98);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2108)
}

pub fn helper_67_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(99);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2109)
}

pub fn helper_67_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(100);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2110)
}

pub fn helper_67_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(101);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2111)
}

pub fn helper_67_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(102);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2112)
}
