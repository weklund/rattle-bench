pub fn mix_77(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(94);
    acc = helper_77_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2309);
    acc = helper_77_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2310);
    acc = helper_77_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2311);
    acc = helper_77_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2312);
    acc = helper_77_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2313);
    acc = helper_77_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2314);
    acc = helper_77_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2315);
    acc = helper_77_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2316);
    acc = helper_77_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2317);
    acc = helper_77_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2318);
    acc = helper_77_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2319);
    acc = helper_77_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2320);
    acc = helper_77_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2321);
    acc = helper_77_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2322);
    acc = helper_77_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2323);
    acc = helper_77_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2324);
    acc = helper_77_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2325);
    acc = helper_77_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2326);
    acc = helper_77_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2327);
    acc = helper_77_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2328);
    acc = helper_77_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2329);
    acc = helper_77_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2330);
    acc = helper_77_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2331);
    acc = helper_77_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2332);
    acc = helper_77_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2333);
    acc = helper_77_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2334);
    acc = helper_77_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2335);
    acc = helper_77_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2336);
    acc = helper_77_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2337);
    acc = helper_77_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2338);
    acc = helper_77_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2339);
    acc = helper_77_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2340);
    acc = helper_77_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2341);
    acc = helper_77_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2342);
    acc = helper_77_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2343);
    acc = helper_77_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2344);
    acc
}

pub fn helper_77_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(77);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2387)
}

pub fn helper_77_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(78);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2388)
}

pub fn helper_77_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(79);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2389)
}

pub fn helper_77_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(80);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2390)
}

pub fn helper_77_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(81);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2391)
}

pub fn helper_77_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(82);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2392)
}

pub fn helper_77_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(83);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2393)
}

pub fn helper_77_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(84);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2394)
}

pub fn helper_77_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(85);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2395)
}

pub fn helper_77_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(86);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2396)
}

pub fn helper_77_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(87);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2397)
}

pub fn helper_77_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(88);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2398)
}

pub fn helper_77_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(89);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2399)
}

pub fn helper_77_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(90);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2400)
}

pub fn helper_77_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(91);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2401)
}

pub fn helper_77_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(92);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2402)
}

pub fn helper_77_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(93);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2403)
}

pub fn helper_77_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(94);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2404)
}

pub fn helper_77_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(95);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2405)
}

pub fn helper_77_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(96);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2406)
}

pub fn helper_77_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(97);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2407)
}

pub fn helper_77_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(98);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2408)
}

pub fn helper_77_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(99);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2409)
}

pub fn helper_77_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(100);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2410)
}

pub fn helper_77_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(101);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2411)
}

pub fn helper_77_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(102);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2412)
}

pub fn helper_77_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(103);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2413)
}

pub fn helper_77_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(104);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2414)
}

pub fn helper_77_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(105);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2415)
}

pub fn helper_77_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(106);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2416)
}

pub fn helper_77_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(107);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2417)
}

pub fn helper_77_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(108);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2418)
}

pub fn helper_77_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(109);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2419)
}

pub fn helper_77_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(110);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2420)
}

pub fn helper_77_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(111);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2421)
}

pub fn helper_77_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(112);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2422)
}
