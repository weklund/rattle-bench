pub fn mix_3(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(20);
    acc = helper_3_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1051);
    acc = helper_3_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1052);
    acc = helper_3_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1053);
    acc = helper_3_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1054);
    acc = helper_3_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1055);
    acc = helper_3_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1056);
    acc = helper_3_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1057);
    acc = helper_3_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1058);
    acc = helper_3_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1059);
    acc = helper_3_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1060);
    acc = helper_3_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1061);
    acc = helper_3_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1062);
    acc = helper_3_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1063);
    acc = helper_3_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1064);
    acc = helper_3_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1065);
    acc = helper_3_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1066);
    acc = helper_3_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1067);
    acc = helper_3_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1068);
    acc = helper_3_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1069);
    acc = helper_3_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1070);
    acc = helper_3_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1071);
    acc = helper_3_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1072);
    acc = helper_3_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1073);
    acc = helper_3_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1074);
    acc = helper_3_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1075);
    acc = helper_3_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1076);
    acc = helper_3_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1077);
    acc = helper_3_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1078);
    acc = helper_3_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1079);
    acc = helper_3_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1080);
    acc = helper_3_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1081);
    acc = helper_3_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1082);
    acc = helper_3_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1083);
    acc = helper_3_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1084);
    acc = helper_3_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1085);
    acc = helper_3_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1086);
    acc
}

pub fn helper_3_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(3);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 93)
}

pub fn helper_3_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(4);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 94)
}

pub fn helper_3_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(5);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 95)
}

pub fn helper_3_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(6);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 96)
}

pub fn helper_3_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(7);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 97)
}

pub fn helper_3_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(8);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 98)
}

pub fn helper_3_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(9);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 99)
}

pub fn helper_3_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(10);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 100)
}

pub fn helper_3_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(11);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 101)
}

pub fn helper_3_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(12);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 102)
}

pub fn helper_3_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(13);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 103)
}

pub fn helper_3_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(14);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 104)
}

pub fn helper_3_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(15);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 105)
}

pub fn helper_3_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(16);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 106)
}

pub fn helper_3_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(17);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 107)
}

pub fn helper_3_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(18);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 108)
}

pub fn helper_3_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(19);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 109)
}

pub fn helper_3_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(20);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 110)
}

pub fn helper_3_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(21);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 111)
}

pub fn helper_3_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(22);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 112)
}

pub fn helper_3_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(23);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 113)
}

pub fn helper_3_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(24);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 114)
}

pub fn helper_3_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(25);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 115)
}

pub fn helper_3_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(26);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 116)
}

pub fn helper_3_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(27);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 117)
}

pub fn helper_3_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(28);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 118)
}

pub fn helper_3_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(29);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 119)
}

pub fn helper_3_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(30);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 120)
}

pub fn helper_3_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(31);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 121)
}

pub fn helper_3_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(32);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 122)
}

pub fn helper_3_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(33);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 123)
}

pub fn helper_3_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(34);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 124)
}

pub fn helper_3_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(35);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 125)
}

pub fn helper_3_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(36);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 126)
}

pub fn helper_3_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(37);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 127)
}

pub fn helper_3_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(38);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 128)
}
