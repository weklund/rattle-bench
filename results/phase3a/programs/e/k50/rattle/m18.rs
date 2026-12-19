pub fn mix_18(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(35);
    acc = helper_18_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1306);
    acc = helper_18_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1307);
    acc = helper_18_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1308);
    acc = helper_18_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1309);
    acc = helper_18_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1310);
    acc = helper_18_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1311);
    acc = helper_18_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1312);
    acc = helper_18_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1313);
    acc = helper_18_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1314);
    acc = helper_18_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1315);
    acc = helper_18_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1316);
    acc = helper_18_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1317);
    acc = helper_18_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1318);
    acc = helper_18_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1319);
    acc = helper_18_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1320);
    acc = helper_18_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1321);
    acc = helper_18_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1322);
    acc = helper_18_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1323);
    acc = helper_18_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1324);
    acc = helper_18_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1325);
    acc = helper_18_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1326);
    acc = helper_18_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1327);
    acc = helper_18_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1328);
    acc = helper_18_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1329);
    acc = helper_18_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1330);
    acc = helper_18_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1331);
    acc = helper_18_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1332);
    acc = helper_18_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1333);
    acc = helper_18_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1334);
    acc = helper_18_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1335);
    acc = helper_18_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1336);
    acc = helper_18_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1337);
    acc = helper_18_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1338);
    acc = helper_18_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1339);
    acc = helper_18_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1340);
    acc = helper_18_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1341);
    acc
}

pub fn helper_18_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(18);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 558)
}

pub fn helper_18_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(19);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 559)
}

pub fn helper_18_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(20);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 560)
}

pub fn helper_18_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(21);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 561)
}

pub fn helper_18_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(22);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 562)
}

pub fn helper_18_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(23);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 563)
}

pub fn helper_18_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(24);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 564)
}

pub fn helper_18_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(25);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 565)
}

pub fn helper_18_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(26);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 566)
}

pub fn helper_18_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(27);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 567)
}

pub fn helper_18_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(28);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 568)
}

pub fn helper_18_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(29);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 569)
}

pub fn helper_18_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(30);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 570)
}

pub fn helper_18_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(31);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 571)
}

pub fn helper_18_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(32);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 572)
}

pub fn helper_18_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(33);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 573)
}

pub fn helper_18_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(34);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 574)
}

pub fn helper_18_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(35);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 575)
}

pub fn helper_18_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(36);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 576)
}

pub fn helper_18_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(37);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 577)
}

pub fn helper_18_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(38);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 578)
}

pub fn helper_18_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(39);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 579)
}

pub fn helper_18_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(40);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 580)
}

pub fn helper_18_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(41);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 581)
}

pub fn helper_18_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(42);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 582)
}

pub fn helper_18_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(43);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 583)
}

pub fn helper_18_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(44);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 584)
}

pub fn helper_18_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(45);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 585)
}

pub fn helper_18_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(46);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 586)
}

pub fn helper_18_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(47);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 587)
}

pub fn helper_18_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(48);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 588)
}

pub fn helper_18_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(49);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 589)
}

pub fn helper_18_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(50);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 590)
}

pub fn helper_18_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(51);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 591)
}

pub fn helper_18_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(52);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 592)
}

pub fn helper_18_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(53);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 593)
}
