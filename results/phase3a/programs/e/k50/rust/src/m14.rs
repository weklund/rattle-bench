pub fn mix_14(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(31);
    acc = helper_14_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1238);
    acc = helper_14_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1239);
    acc = helper_14_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1240);
    acc = helper_14_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1241);
    acc = helper_14_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1242);
    acc = helper_14_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1243);
    acc = helper_14_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1244);
    acc = helper_14_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1245);
    acc = helper_14_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1246);
    acc = helper_14_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1247);
    acc = helper_14_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1248);
    acc = helper_14_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1249);
    acc = helper_14_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1250);
    acc = helper_14_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1251);
    acc = helper_14_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1252);
    acc = helper_14_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1253);
    acc = helper_14_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1254);
    acc = helper_14_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1255);
    acc = helper_14_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1256);
    acc = helper_14_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1257);
    acc = helper_14_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1258);
    acc = helper_14_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1259);
    acc = helper_14_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1260);
    acc = helper_14_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1261);
    acc = helper_14_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1262);
    acc = helper_14_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1263);
    acc = helper_14_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1264);
    acc = helper_14_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1265);
    acc = helper_14_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1266);
    acc = helper_14_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1267);
    acc = helper_14_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1268);
    acc = helper_14_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1269);
    acc = helper_14_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1270);
    acc = helper_14_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1271);
    acc = helper_14_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1272);
    acc = helper_14_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1273);
    acc
}

pub fn helper_14_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(14);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 434)
}

pub fn helper_14_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(15);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 435)
}

pub fn helper_14_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(16);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 436)
}

pub fn helper_14_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(17);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 437)
}

pub fn helper_14_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(18);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 438)
}

pub fn helper_14_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(19);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 439)
}

pub fn helper_14_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(20);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 440)
}

pub fn helper_14_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(21);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 441)
}

pub fn helper_14_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(22);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 442)
}

pub fn helper_14_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(23);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 443)
}

pub fn helper_14_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(24);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 444)
}

pub fn helper_14_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(25);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 445)
}

pub fn helper_14_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(26);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 446)
}

pub fn helper_14_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(27);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 447)
}

pub fn helper_14_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(28);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 448)
}

pub fn helper_14_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(29);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 449)
}

pub fn helper_14_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(30);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 450)
}

pub fn helper_14_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(31);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 451)
}

pub fn helper_14_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(32);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 452)
}

pub fn helper_14_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(33);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 453)
}

pub fn helper_14_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(34);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 454)
}

pub fn helper_14_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(35);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 455)
}

pub fn helper_14_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(36);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 456)
}

pub fn helper_14_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(37);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 457)
}

pub fn helper_14_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(38);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 458)
}

pub fn helper_14_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(39);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 459)
}

pub fn helper_14_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(40);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 460)
}

pub fn helper_14_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(41);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 461)
}

pub fn helper_14_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(42);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 462)
}

pub fn helper_14_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(43);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 463)
}

pub fn helper_14_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(44);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 464)
}

pub fn helper_14_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(45);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 465)
}

pub fn helper_14_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(46);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 466)
}

pub fn helper_14_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(47);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 467)
}

pub fn helper_14_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(48);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 468)
}

pub fn helper_14_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(49);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 469)
}
