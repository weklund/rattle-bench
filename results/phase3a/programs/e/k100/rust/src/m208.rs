pub fn mix_208(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(225);
    acc = helper_208_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4536);
    acc = helper_208_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4537);
    acc = helper_208_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4538);
    acc = helper_208_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4539);
    acc = helper_208_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4540);
    acc = helper_208_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4541);
    acc = helper_208_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4542);
    acc = helper_208_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4543);
    acc = helper_208_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4544);
    acc = helper_208_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4545);
    acc = helper_208_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4546);
    acc = helper_208_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4547);
    acc = helper_208_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4548);
    acc = helper_208_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4549);
    acc = helper_208_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4550);
    acc = helper_208_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4551);
    acc = helper_208_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4552);
    acc = helper_208_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4553);
    acc = helper_208_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4554);
    acc = helper_208_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4555);
    acc = helper_208_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4556);
    acc = helper_208_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4557);
    acc = helper_208_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4558);
    acc = helper_208_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4559);
    acc = helper_208_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4560);
    acc = helper_208_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4561);
    acc = helper_208_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4562);
    acc = helper_208_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4563);
    acc = helper_208_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4564);
    acc = helper_208_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4565);
    acc = helper_208_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4566);
    acc = helper_208_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4567);
    acc = helper_208_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4568);
    acc = helper_208_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4569);
    acc = helper_208_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4570);
    acc = helper_208_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4571);
    acc
}

pub fn helper_208_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(208);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6448)
}

pub fn helper_208_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(209);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6449)
}

pub fn helper_208_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(210);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6450)
}

pub fn helper_208_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(211);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6451)
}

pub fn helper_208_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(212);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6452)
}

pub fn helper_208_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(213);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6453)
}

pub fn helper_208_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(214);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6454)
}

pub fn helper_208_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(215);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6455)
}

pub fn helper_208_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(216);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6456)
}

pub fn helper_208_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(217);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6457)
}

pub fn helper_208_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(218);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6458)
}

pub fn helper_208_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(219);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6459)
}

pub fn helper_208_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(220);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6460)
}

pub fn helper_208_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(221);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6461)
}

pub fn helper_208_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(222);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6462)
}

pub fn helper_208_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(223);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6463)
}

pub fn helper_208_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(224);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6464)
}

pub fn helper_208_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(225);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6465)
}

pub fn helper_208_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(226);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6466)
}

pub fn helper_208_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(227);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6467)
}

pub fn helper_208_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(228);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6468)
}

pub fn helper_208_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(229);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6469)
}

pub fn helper_208_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(230);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6470)
}

pub fn helper_208_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(231);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6471)
}

pub fn helper_208_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(232);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6472)
}

pub fn helper_208_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(233);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6473)
}

pub fn helper_208_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(234);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6474)
}

pub fn helper_208_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(235);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6475)
}

pub fn helper_208_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(236);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6476)
}

pub fn helper_208_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(237);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6477)
}

pub fn helper_208_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(238);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6478)
}

pub fn helper_208_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(239);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6479)
}

pub fn helper_208_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(240);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6480)
}

pub fn helper_208_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(241);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6481)
}

pub fn helper_208_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(242);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6482)
}

pub fn helper_208_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(243);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6483)
}
