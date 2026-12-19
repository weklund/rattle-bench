pub fn mix_0(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(17);
    acc = helper_0_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1000);
    acc = helper_0_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1001);
    acc = helper_0_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1002);
    acc = helper_0_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1003);
    acc = helper_0_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1004);
    acc = helper_0_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1005);
    acc = helper_0_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1006);
    acc = helper_0_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1007);
    acc = helper_0_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1008);
    acc = helper_0_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1009);
    acc = helper_0_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1010);
    acc = helper_0_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1011);
    acc = helper_0_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1012);
    acc = helper_0_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1013);
    acc = helper_0_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1014);
    acc = helper_0_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1015);
    acc = helper_0_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1016);
    acc = helper_0_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1017);
    acc = helper_0_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1018);
    acc = helper_0_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1019);
    acc = helper_0_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1020);
    acc = helper_0_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1021);
    acc = helper_0_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1022);
    acc = helper_0_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1023);
    acc = helper_0_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1024);
    acc = helper_0_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1025);
    acc = helper_0_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1026);
    acc = helper_0_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1027);
    acc = helper_0_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1028);
    acc = helper_0_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1029);
    acc = helper_0_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1030);
    acc = helper_0_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1031);
    acc = helper_0_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1032);
    acc = helper_0_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1033);
    acc = helper_0_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1034);
    acc = helper_0_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1035);
    acc
}

pub fn helper_0_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(0);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 0)
}

pub fn helper_0_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(1);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1)
}

pub fn helper_0_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(2);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2)
}

pub fn helper_0_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(3);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3)
}

pub fn helper_0_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(4);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4)
}

pub fn helper_0_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(5);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5)
}

pub fn helper_0_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(6);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6)
}

pub fn helper_0_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(7);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7)
}

pub fn helper_0_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(8);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8)
}

pub fn helper_0_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(9);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9)
}

pub fn helper_0_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(10);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10)
}

pub fn helper_0_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(11);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11)
}

pub fn helper_0_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(12);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 12)
}

pub fn helper_0_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(13);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 13)
}

pub fn helper_0_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(14);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 14)
}

pub fn helper_0_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(15);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 15)
}

pub fn helper_0_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(16);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 16)
}

pub fn helper_0_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(17);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 17)
}

pub fn helper_0_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(18);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 18)
}

pub fn helper_0_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(19);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 19)
}

pub fn helper_0_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(20);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 20)
}

pub fn helper_0_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(21);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 21)
}

pub fn helper_0_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(22);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 22)
}

pub fn helper_0_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(23);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 23)
}

pub fn helper_0_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(24);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 24)
}

pub fn helper_0_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(25);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 25)
}

pub fn helper_0_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(26);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 26)
}

pub fn helper_0_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(27);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 27)
}

pub fn helper_0_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(28);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 28)
}

pub fn helper_0_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(29);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 29)
}

pub fn helper_0_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(30);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 30)
}

pub fn helper_0_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(31);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 31)
}

pub fn helper_0_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(32);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 32)
}

pub fn helper_0_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(33);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 33)
}

pub fn helper_0_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(34);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 34)
}

pub fn helper_0_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(35);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 35)
}
