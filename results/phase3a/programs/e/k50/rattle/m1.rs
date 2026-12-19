pub fn mix_1(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(18);
    acc = helper_1_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1017);
    acc = helper_1_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1018);
    acc = helper_1_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1019);
    acc = helper_1_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1020);
    acc = helper_1_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1021);
    acc = helper_1_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1022);
    acc = helper_1_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1023);
    acc = helper_1_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1024);
    acc = helper_1_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1025);
    acc = helper_1_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1026);
    acc = helper_1_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1027);
    acc = helper_1_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1028);
    acc = helper_1_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1029);
    acc = helper_1_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1030);
    acc = helper_1_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1031);
    acc = helper_1_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1032);
    acc = helper_1_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1033);
    acc = helper_1_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1034);
    acc = helper_1_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1035);
    acc = helper_1_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1036);
    acc = helper_1_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1037);
    acc = helper_1_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1038);
    acc = helper_1_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1039);
    acc = helper_1_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1040);
    acc = helper_1_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1041);
    acc = helper_1_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1042);
    acc = helper_1_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1043);
    acc = helper_1_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1044);
    acc = helper_1_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1045);
    acc = helper_1_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1046);
    acc = helper_1_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1047);
    acc = helper_1_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1048);
    acc = helper_1_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1049);
    acc = helper_1_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1050);
    acc = helper_1_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1051);
    acc = helper_1_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1052);
    acc
}

pub fn helper_1_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(1);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 31)
}

pub fn helper_1_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(2);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 32)
}

pub fn helper_1_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(3);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 33)
}

pub fn helper_1_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(4);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 34)
}

pub fn helper_1_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(5);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 35)
}

pub fn helper_1_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(6);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 36)
}

pub fn helper_1_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(7);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 37)
}

pub fn helper_1_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(8);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 38)
}

pub fn helper_1_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(9);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 39)
}

pub fn helper_1_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(10);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 40)
}

pub fn helper_1_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(11);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 41)
}

pub fn helper_1_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(12);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 42)
}

pub fn helper_1_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(13);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 43)
}

pub fn helper_1_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(14);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 44)
}

pub fn helper_1_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(15);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 45)
}

pub fn helper_1_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(16);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 46)
}

pub fn helper_1_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(17);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 47)
}

pub fn helper_1_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(18);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 48)
}

pub fn helper_1_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(19);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 49)
}

pub fn helper_1_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(20);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 50)
}

pub fn helper_1_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(21);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 51)
}

pub fn helper_1_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(22);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 52)
}

pub fn helper_1_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(23);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 53)
}

pub fn helper_1_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(24);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 54)
}

pub fn helper_1_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(25);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 55)
}

pub fn helper_1_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(26);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 56)
}

pub fn helper_1_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(27);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 57)
}

pub fn helper_1_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(28);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 58)
}

pub fn helper_1_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(29);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 59)
}

pub fn helper_1_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(30);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 60)
}

pub fn helper_1_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(31);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 61)
}

pub fn helper_1_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(32);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 62)
}

pub fn helper_1_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(33);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 63)
}

pub fn helper_1_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(34);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 64)
}

pub fn helper_1_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(35);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 65)
}

pub fn helper_1_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(36);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 66)
}
