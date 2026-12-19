pub fn mix_13(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(30);
    acc = helper_13_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1221);
    acc = helper_13_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1222);
    acc = helper_13_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1223);
    acc = helper_13_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1224);
    acc = helper_13_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1225);
    acc = helper_13_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1226);
    acc = helper_13_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1227);
    acc = helper_13_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1228);
    acc = helper_13_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1229);
    acc = helper_13_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1230);
    acc = helper_13_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1231);
    acc = helper_13_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1232);
    acc = helper_13_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1233);
    acc = helper_13_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1234);
    acc = helper_13_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1235);
    acc = helper_13_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1236);
    acc = helper_13_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1237);
    acc = helper_13_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1238);
    acc = helper_13_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1239);
    acc = helper_13_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1240);
    acc = helper_13_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1241);
    acc = helper_13_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1242);
    acc = helper_13_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1243);
    acc = helper_13_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1244);
    acc = helper_13_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1245);
    acc = helper_13_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1246);
    acc = helper_13_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1247);
    acc = helper_13_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1248);
    acc = helper_13_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1249);
    acc = helper_13_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1250);
    acc = helper_13_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1251);
    acc = helper_13_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1252);
    acc = helper_13_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1253);
    acc = helper_13_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1254);
    acc = helper_13_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1255);
    acc = helper_13_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1256);
    acc
}

pub fn helper_13_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(13);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 403)
}

pub fn helper_13_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(14);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 404)
}

pub fn helper_13_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(15);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 405)
}

pub fn helper_13_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(16);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 406)
}

pub fn helper_13_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(17);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 407)
}

pub fn helper_13_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(18);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 408)
}

pub fn helper_13_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(19);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 409)
}

pub fn helper_13_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(20);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 410)
}

pub fn helper_13_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(21);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 411)
}

pub fn helper_13_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(22);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 412)
}

pub fn helper_13_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(23);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 413)
}

pub fn helper_13_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(24);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 414)
}

pub fn helper_13_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(25);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 415)
}

pub fn helper_13_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(26);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 416)
}

pub fn helper_13_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(27);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 417)
}

pub fn helper_13_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(28);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 418)
}

pub fn helper_13_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(29);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 419)
}

pub fn helper_13_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(30);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 420)
}

pub fn helper_13_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(31);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 421)
}

pub fn helper_13_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(32);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 422)
}

pub fn helper_13_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(33);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 423)
}

pub fn helper_13_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(34);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 424)
}

pub fn helper_13_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(35);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 425)
}

pub fn helper_13_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(36);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 426)
}

pub fn helper_13_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(37);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 427)
}

pub fn helper_13_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(38);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 428)
}

pub fn helper_13_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(39);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 429)
}

pub fn helper_13_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(40);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 430)
}

pub fn helper_13_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(41);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 431)
}

pub fn helper_13_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(42);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 432)
}

pub fn helper_13_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(43);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 433)
}

pub fn helper_13_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(44);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 434)
}

pub fn helper_13_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(45);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 435)
}

pub fn helper_13_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(46);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 436)
}

pub fn helper_13_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(47);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 437)
}

pub fn helper_13_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(48);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 438)
}
