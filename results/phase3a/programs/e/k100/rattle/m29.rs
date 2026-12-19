pub fn mix_29(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(46);
    acc = helper_29_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1493);
    acc = helper_29_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1494);
    acc = helper_29_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1495);
    acc = helper_29_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1496);
    acc = helper_29_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1497);
    acc = helper_29_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1498);
    acc = helper_29_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1499);
    acc = helper_29_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1500);
    acc = helper_29_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1501);
    acc = helper_29_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1502);
    acc = helper_29_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1503);
    acc = helper_29_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1504);
    acc = helper_29_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1505);
    acc = helper_29_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1506);
    acc = helper_29_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1507);
    acc = helper_29_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1508);
    acc = helper_29_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1509);
    acc = helper_29_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1510);
    acc = helper_29_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1511);
    acc = helper_29_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1512);
    acc = helper_29_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1513);
    acc = helper_29_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1514);
    acc = helper_29_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1515);
    acc = helper_29_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1516);
    acc = helper_29_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1517);
    acc = helper_29_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1518);
    acc = helper_29_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1519);
    acc = helper_29_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1520);
    acc = helper_29_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1521);
    acc = helper_29_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1522);
    acc = helper_29_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1523);
    acc = helper_29_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1524);
    acc = helper_29_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1525);
    acc = helper_29_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1526);
    acc = helper_29_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1527);
    acc = helper_29_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1528);
    acc
}

pub fn helper_29_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(29);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 899)
}

pub fn helper_29_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(30);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 900)
}

pub fn helper_29_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(31);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 901)
}

pub fn helper_29_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(32);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 902)
}

pub fn helper_29_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(33);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 903)
}

pub fn helper_29_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(34);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 904)
}

pub fn helper_29_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(35);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 905)
}

pub fn helper_29_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(36);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 906)
}

pub fn helper_29_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(37);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 907)
}

pub fn helper_29_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(38);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 908)
}

pub fn helper_29_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(39);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 909)
}

pub fn helper_29_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(40);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 910)
}

pub fn helper_29_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(41);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 911)
}

pub fn helper_29_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(42);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 912)
}

pub fn helper_29_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(43);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 913)
}

pub fn helper_29_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(44);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 914)
}

pub fn helper_29_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(45);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 915)
}

pub fn helper_29_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(46);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 916)
}

pub fn helper_29_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(47);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 917)
}

pub fn helper_29_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(48);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 918)
}

pub fn helper_29_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(49);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 919)
}

pub fn helper_29_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(50);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 920)
}

pub fn helper_29_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(51);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 921)
}

pub fn helper_29_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(52);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 922)
}

pub fn helper_29_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(53);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 923)
}

pub fn helper_29_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(54);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 924)
}

pub fn helper_29_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(55);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 925)
}

pub fn helper_29_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(56);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 926)
}

pub fn helper_29_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(57);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 927)
}

pub fn helper_29_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(58);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 928)
}

pub fn helper_29_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(59);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 929)
}

pub fn helper_29_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(60);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 930)
}

pub fn helper_29_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(61);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 931)
}

pub fn helper_29_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(62);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 932)
}

pub fn helper_29_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(63);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 933)
}

pub fn helper_29_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(64);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 934)
}
