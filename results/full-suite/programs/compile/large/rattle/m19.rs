pub fn mix_19(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(36);
    acc = helper_19_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1323);
    acc = helper_19_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1324);
    acc = helper_19_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1325);
    acc = helper_19_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1326);
    acc = helper_19_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1327);
    acc = helper_19_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1328);
    acc = helper_19_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1329);
    acc = helper_19_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1330);
    acc = helper_19_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1331);
    acc = helper_19_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1332);
    acc = helper_19_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1333);
    acc = helper_19_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1334);
    acc = helper_19_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1335);
    acc = helper_19_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1336);
    acc = helper_19_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1337);
    acc = helper_19_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1338);
    acc = helper_19_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1339);
    acc = helper_19_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1340);
    acc = helper_19_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1341);
    acc = helper_19_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1342);
    acc = helper_19_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1343);
    acc = helper_19_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1344);
    acc = helper_19_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1345);
    acc = helper_19_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1346);
    acc = helper_19_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1347);
    acc = helper_19_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1348);
    acc = helper_19_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1349);
    acc = helper_19_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1350);
    acc = helper_19_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1351);
    acc = helper_19_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1352);
    acc = helper_19_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1353);
    acc = helper_19_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1354);
    acc = helper_19_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1355);
    acc = helper_19_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1356);
    acc = helper_19_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1357);
    acc = helper_19_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1358);
    acc
}

pub fn helper_19_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(19);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 589)
}

pub fn helper_19_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(20);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 590)
}

pub fn helper_19_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(21);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 591)
}

pub fn helper_19_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(22);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 592)
}

pub fn helper_19_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(23);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 593)
}

pub fn helper_19_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(24);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 594)
}

pub fn helper_19_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(25);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 595)
}

pub fn helper_19_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(26);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 596)
}

pub fn helper_19_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(27);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 597)
}

pub fn helper_19_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(28);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 598)
}

pub fn helper_19_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(29);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 599)
}

pub fn helper_19_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(30);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 600)
}

pub fn helper_19_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(31);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 601)
}

pub fn helper_19_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(32);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 602)
}

pub fn helper_19_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(33);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 603)
}

pub fn helper_19_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(34);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 604)
}

pub fn helper_19_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(35);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 605)
}

pub fn helper_19_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(36);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 606)
}

pub fn helper_19_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(37);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 607)
}

pub fn helper_19_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(38);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 608)
}

pub fn helper_19_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(39);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 609)
}

pub fn helper_19_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(40);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 610)
}

pub fn helper_19_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(41);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 611)
}

pub fn helper_19_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(42);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 612)
}

pub fn helper_19_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(43);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 613)
}

pub fn helper_19_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(44);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 614)
}

pub fn helper_19_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(45);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 615)
}

pub fn helper_19_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(46);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 616)
}

pub fn helper_19_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(47);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 617)
}

pub fn helper_19_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(48);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 618)
}

pub fn helper_19_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(49);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 619)
}

pub fn helper_19_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(50);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 620)
}

pub fn helper_19_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(51);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 621)
}

pub fn helper_19_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(52);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 622)
}

pub fn helper_19_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(53);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 623)
}

pub fn helper_19_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(54);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 624)
}
