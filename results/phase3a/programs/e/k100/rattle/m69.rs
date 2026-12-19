pub fn mix_69(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(86);
    acc = helper_69_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2173);
    acc = helper_69_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2174);
    acc = helper_69_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2175);
    acc = helper_69_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2176);
    acc = helper_69_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2177);
    acc = helper_69_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2178);
    acc = helper_69_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2179);
    acc = helper_69_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2180);
    acc = helper_69_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2181);
    acc = helper_69_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2182);
    acc = helper_69_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2183);
    acc = helper_69_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2184);
    acc = helper_69_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2185);
    acc = helper_69_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2186);
    acc = helper_69_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2187);
    acc = helper_69_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2188);
    acc = helper_69_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2189);
    acc = helper_69_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2190);
    acc = helper_69_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2191);
    acc = helper_69_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2192);
    acc = helper_69_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2193);
    acc = helper_69_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2194);
    acc = helper_69_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2195);
    acc = helper_69_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2196);
    acc = helper_69_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2197);
    acc = helper_69_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2198);
    acc = helper_69_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2199);
    acc = helper_69_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2200);
    acc = helper_69_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2201);
    acc = helper_69_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2202);
    acc = helper_69_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2203);
    acc = helper_69_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2204);
    acc = helper_69_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2205);
    acc = helper_69_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2206);
    acc = helper_69_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2207);
    acc = helper_69_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2208);
    acc
}

pub fn helper_69_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(69);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2139)
}

pub fn helper_69_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(70);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2140)
}

pub fn helper_69_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(71);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2141)
}

pub fn helper_69_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(72);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2142)
}

pub fn helper_69_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(73);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2143)
}

pub fn helper_69_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(74);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2144)
}

pub fn helper_69_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(75);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2145)
}

pub fn helper_69_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(76);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2146)
}

pub fn helper_69_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(77);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2147)
}

pub fn helper_69_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(78);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2148)
}

pub fn helper_69_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(79);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2149)
}

pub fn helper_69_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(80);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2150)
}

pub fn helper_69_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(81);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2151)
}

pub fn helper_69_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(82);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2152)
}

pub fn helper_69_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(83);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2153)
}

pub fn helper_69_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(84);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2154)
}

pub fn helper_69_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(85);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2155)
}

pub fn helper_69_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(86);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2156)
}

pub fn helper_69_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(87);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2157)
}

pub fn helper_69_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(88);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2158)
}

pub fn helper_69_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(89);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2159)
}

pub fn helper_69_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(90);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2160)
}

pub fn helper_69_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(91);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2161)
}

pub fn helper_69_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(92);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2162)
}

pub fn helper_69_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(93);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2163)
}

pub fn helper_69_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(94);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2164)
}

pub fn helper_69_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(95);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2165)
}

pub fn helper_69_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(96);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2166)
}

pub fn helper_69_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(97);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2167)
}

pub fn helper_69_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(98);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2168)
}

pub fn helper_69_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(99);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2169)
}

pub fn helper_69_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(100);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2170)
}

pub fn helper_69_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(101);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2171)
}

pub fn helper_69_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(102);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2172)
}

pub fn helper_69_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(103);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2173)
}

pub fn helper_69_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(104);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2174)
}
