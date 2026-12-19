pub fn mix_4(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(21);
    acc = helper_4_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1068);
    acc = helper_4_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1069);
    acc = helper_4_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1070);
    acc = helper_4_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1071);
    acc = helper_4_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1072);
    acc = helper_4_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1073);
    acc = helper_4_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1074);
    acc = helper_4_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1075);
    acc = helper_4_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1076);
    acc = helper_4_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1077);
    acc = helper_4_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1078);
    acc = helper_4_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1079);
    acc = helper_4_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1080);
    acc = helper_4_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1081);
    acc = helper_4_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1082);
    acc = helper_4_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1083);
    acc = helper_4_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1084);
    acc = helper_4_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1085);
    acc = helper_4_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1086);
    acc = helper_4_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1087);
    acc = helper_4_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1088);
    acc = helper_4_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1089);
    acc = helper_4_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1090);
    acc = helper_4_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1091);
    acc = helper_4_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1092);
    acc = helper_4_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1093);
    acc = helper_4_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1094);
    acc = helper_4_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1095);
    acc = helper_4_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1096);
    acc = helper_4_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1097);
    acc = helper_4_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1098);
    acc = helper_4_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1099);
    acc = helper_4_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1100);
    acc = helper_4_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1101);
    acc = helper_4_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1102);
    acc = helper_4_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1103);
    acc
}

pub fn helper_4_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(4);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 124)
}

pub fn helper_4_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(5);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 125)
}

pub fn helper_4_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(6);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 126)
}

pub fn helper_4_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(7);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 127)
}

pub fn helper_4_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(8);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 128)
}

pub fn helper_4_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(9);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 129)
}

pub fn helper_4_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(10);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 130)
}

pub fn helper_4_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(11);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 131)
}

pub fn helper_4_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(12);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 132)
}

pub fn helper_4_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(13);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 133)
}

pub fn helper_4_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(14);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 134)
}

pub fn helper_4_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(15);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 135)
}

pub fn helper_4_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(16);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 136)
}

pub fn helper_4_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(17);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 137)
}

pub fn helper_4_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(18);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 138)
}

pub fn helper_4_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(19);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 139)
}

pub fn helper_4_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(20);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 140)
}

pub fn helper_4_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(21);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 141)
}

pub fn helper_4_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(22);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 142)
}

pub fn helper_4_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(23);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 143)
}

pub fn helper_4_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(24);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 144)
}

pub fn helper_4_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(25);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 145)
}

pub fn helper_4_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(26);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 146)
}

pub fn helper_4_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(27);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 147)
}

pub fn helper_4_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(28);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 148)
}

pub fn helper_4_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(29);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 149)
}

pub fn helper_4_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(30);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 150)
}

pub fn helper_4_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(31);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 151)
}

pub fn helper_4_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(32);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 152)
}

pub fn helper_4_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(33);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 153)
}

pub fn helper_4_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(34);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 154)
}

pub fn helper_4_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(35);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 155)
}

pub fn helper_4_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(36);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 156)
}

pub fn helper_4_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(37);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 157)
}

pub fn helper_4_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(38);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 158)
}

pub fn helper_4_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(39);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 159)
}
