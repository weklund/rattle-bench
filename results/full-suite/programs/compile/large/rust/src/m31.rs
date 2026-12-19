pub fn mix_31(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(48);
    acc = helper_31_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1527);
    acc = helper_31_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1528);
    acc = helper_31_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1529);
    acc = helper_31_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1530);
    acc = helper_31_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1531);
    acc = helper_31_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1532);
    acc = helper_31_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 1533);
    acc = helper_31_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 1534);
    acc = helper_31_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 1535);
    acc = helper_31_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 1536);
    acc = helper_31_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 1537);
    acc = helper_31_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 1538);
    acc = helper_31_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 1539);
    acc = helper_31_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 1540);
    acc = helper_31_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 1541);
    acc = helper_31_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 1542);
    acc = helper_31_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 1543);
    acc = helper_31_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 1544);
    acc = helper_31_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 1545);
    acc = helper_31_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 1546);
    acc = helper_31_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 1547);
    acc = helper_31_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 1548);
    acc = helper_31_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 1549);
    acc = helper_31_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 1550);
    acc = helper_31_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 1551);
    acc = helper_31_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 1552);
    acc = helper_31_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 1553);
    acc = helper_31_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 1554);
    acc = helper_31_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 1555);
    acc = helper_31_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 1556);
    acc = helper_31_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 1557);
    acc = helper_31_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1558);
    acc = helper_31_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1559);
    acc = helper_31_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1560);
    acc = helper_31_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1561);
    acc = helper_31_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1562);
    acc
}

pub fn helper_31_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(31);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 961)
}

pub fn helper_31_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(32);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 962)
}

pub fn helper_31_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(33);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 963)
}

pub fn helper_31_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(34);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 964)
}

pub fn helper_31_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(35);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 965)
}

pub fn helper_31_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(36);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 966)
}

pub fn helper_31_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(37);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 967)
}

pub fn helper_31_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(38);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 968)
}

pub fn helper_31_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(39);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 969)
}

pub fn helper_31_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(40);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 970)
}

pub fn helper_31_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(41);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 971)
}

pub fn helper_31_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(42);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 972)
}

pub fn helper_31_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(43);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 973)
}

pub fn helper_31_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(44);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 974)
}

pub fn helper_31_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(45);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 975)
}

pub fn helper_31_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(46);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 976)
}

pub fn helper_31_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(47);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 977)
}

pub fn helper_31_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(48);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 978)
}

pub fn helper_31_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(49);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 979)
}

pub fn helper_31_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(50);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 980)
}

pub fn helper_31_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(51);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 981)
}

pub fn helper_31_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(52);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 982)
}

pub fn helper_31_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(53);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 983)
}

pub fn helper_31_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(54);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 984)
}

pub fn helper_31_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(55);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 985)
}

pub fn helper_31_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(56);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 986)
}

pub fn helper_31_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(57);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 987)
}

pub fn helper_31_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(58);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 988)
}

pub fn helper_31_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(59);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 989)
}

pub fn helper_31_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(60);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 990)
}

pub fn helper_31_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(61);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 991)
}

pub fn helper_31_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(62);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 992)
}

pub fn helper_31_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(63);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 993)
}

pub fn helper_31_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(64);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 994)
}

pub fn helper_31_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(65);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 995)
}

pub fn helper_31_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(66);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 996)
}
