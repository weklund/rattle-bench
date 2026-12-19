pub fn mix_2(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(19);
    acc = helper_2_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1034);
    acc = helper_2_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1035);
    acc = helper_2_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1036);
    acc = helper_2_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1037);
    acc = helper_2_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1038);
    acc = helper_2_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1039);
    acc = helper_2_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1040);
    acc = helper_2_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1041);
    acc = helper_2_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1042);
    acc = helper_2_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1043);
    acc = helper_2_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1044);
    acc = helper_2_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1045);
    acc = helper_2_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1046);
    acc = helper_2_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1047);
    acc = helper_2_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1048);
    acc = helper_2_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1049);
    acc = helper_2_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1050);
    acc = helper_2_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1051);
    acc = helper_2_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1052);
    acc = helper_2_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1053);
    acc = helper_2_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1054);
    acc = helper_2_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1055);
    acc = helper_2_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1056);
    acc = helper_2_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1057);
    acc = helper_2_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1058);
    acc = helper_2_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1059);
    acc = helper_2_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1060);
    acc = helper_2_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1061);
    acc = helper_2_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1062);
    acc = helper_2_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1063);
    acc = helper_2_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1064);
    acc = helper_2_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1065);
    acc = helper_2_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1066);
    acc = helper_2_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1067);
    acc = helper_2_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1068);
    acc = helper_2_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1069);
    acc
}

pub fn helper_2_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(2);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 62)
}

pub fn helper_2_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(3);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 63)
}

pub fn helper_2_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(4);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 64)
}

pub fn helper_2_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(5);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 65)
}

pub fn helper_2_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(6);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 66)
}

pub fn helper_2_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(7);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 67)
}

pub fn helper_2_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(8);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 68)
}

pub fn helper_2_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(9);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 69)
}

pub fn helper_2_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(10);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 70)
}

pub fn helper_2_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(11);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 71)
}

pub fn helper_2_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(12);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 72)
}

pub fn helper_2_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(13);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 73)
}

pub fn helper_2_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(14);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 74)
}

pub fn helper_2_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(15);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 75)
}

pub fn helper_2_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(16);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 76)
}

pub fn helper_2_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(17);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 77)
}

pub fn helper_2_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(18);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 78)
}

pub fn helper_2_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(19);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 79)
}

pub fn helper_2_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(20);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 80)
}

pub fn helper_2_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(21);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 81)
}

pub fn helper_2_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(22);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 82)
}

pub fn helper_2_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(23);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 83)
}

pub fn helper_2_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(24);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 84)
}

pub fn helper_2_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(25);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 85)
}

pub fn helper_2_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(26);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 86)
}

pub fn helper_2_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(27);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 87)
}

pub fn helper_2_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(28);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 88)
}

pub fn helper_2_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(29);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 89)
}

pub fn helper_2_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(30);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 90)
}

pub fn helper_2_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(31);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 91)
}

pub fn helper_2_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(32);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 92)
}

pub fn helper_2_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(33);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 93)
}

pub fn helper_2_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(34);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 94)
}

pub fn helper_2_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(35);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 95)
}

pub fn helper_2_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(36);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 96)
}

pub fn helper_2_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(37);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 97)
}
