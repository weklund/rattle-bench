pub fn mix_30(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(47);
    acc = helper_30_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1510);
    acc = helper_30_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1511);
    acc = helper_30_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1512);
    acc = helper_30_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1513);
    acc = helper_30_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1514);
    acc = helper_30_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1515);
    acc = helper_30_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1516);
    acc = helper_30_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1517);
    acc = helper_30_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1518);
    acc = helper_30_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1519);
    acc = helper_30_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1520);
    acc = helper_30_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1521);
    acc = helper_30_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1522);
    acc = helper_30_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1523);
    acc = helper_30_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1524);
    acc = helper_30_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1525);
    acc = helper_30_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1526);
    acc = helper_30_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1527);
    acc = helper_30_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1528);
    acc = helper_30_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1529);
    acc = helper_30_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1530);
    acc = helper_30_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1531);
    acc = helper_30_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1532);
    acc = helper_30_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1533);
    acc = helper_30_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1534);
    acc = helper_30_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1535);
    acc = helper_30_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1536);
    acc = helper_30_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1537);
    acc = helper_30_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1538);
    acc = helper_30_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1539);
    acc = helper_30_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1540);
    acc = helper_30_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1541);
    acc = helper_30_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1542);
    acc = helper_30_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1543);
    acc = helper_30_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1544);
    acc = helper_30_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1545);
    acc
}

pub fn helper_30_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(30);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 930)
}

pub fn helper_30_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(31);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 931)
}

pub fn helper_30_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(32);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 932)
}

pub fn helper_30_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(33);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 933)
}

pub fn helper_30_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(34);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 934)
}

pub fn helper_30_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(35);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 935)
}

pub fn helper_30_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(36);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 936)
}

pub fn helper_30_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(37);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 937)
}

pub fn helper_30_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(38);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 938)
}

pub fn helper_30_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(39);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 939)
}

pub fn helper_30_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(40);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 940)
}

pub fn helper_30_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(41);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 941)
}

pub fn helper_30_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(42);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 942)
}

pub fn helper_30_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(43);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 943)
}

pub fn helper_30_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(44);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 944)
}

pub fn helper_30_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(45);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 945)
}

pub fn helper_30_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(46);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 946)
}

pub fn helper_30_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(47);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 947)
}

pub fn helper_30_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(48);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 948)
}

pub fn helper_30_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(49);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 949)
}

pub fn helper_30_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(50);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 950)
}

pub fn helper_30_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(51);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 951)
}

pub fn helper_30_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(52);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 952)
}

pub fn helper_30_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(53);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 953)
}

pub fn helper_30_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(54);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 954)
}

pub fn helper_30_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(55);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 955)
}

pub fn helper_30_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(56);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 956)
}

pub fn helper_30_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(57);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 957)
}

pub fn helper_30_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(58);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 958)
}

pub fn helper_30_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(59);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 959)
}

pub fn helper_30_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(60);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 960)
}

pub fn helper_30_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(61);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 961)
}

pub fn helper_30_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(62);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 962)
}

pub fn helper_30_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(63);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 963)
}

pub fn helper_30_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(64);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 964)
}

pub fn helper_30_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(65);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 965)
}
