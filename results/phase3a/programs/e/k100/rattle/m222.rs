pub fn mix_222(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(239);
    acc = helper_222_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4774);
    acc = helper_222_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4775);
    acc = helper_222_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4776);
    acc = helper_222_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4777);
    acc = helper_222_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4778);
    acc = helper_222_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4779);
    acc = helper_222_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4780);
    acc = helper_222_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4781);
    acc = helper_222_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4782);
    acc = helper_222_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4783);
    acc = helper_222_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4784);
    acc = helper_222_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4785);
    acc = helper_222_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4786);
    acc = helper_222_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4787);
    acc = helper_222_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4788);
    acc = helper_222_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4789);
    acc = helper_222_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4790);
    acc = helper_222_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4791);
    acc = helper_222_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4792);
    acc = helper_222_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4793);
    acc = helper_222_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4794);
    acc = helper_222_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4795);
    acc = helper_222_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4796);
    acc = helper_222_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4797);
    acc = helper_222_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4798);
    acc = helper_222_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4799);
    acc = helper_222_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4800);
    acc = helper_222_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4801);
    acc = helper_222_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4802);
    acc = helper_222_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4803);
    acc = helper_222_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4804);
    acc = helper_222_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4805);
    acc = helper_222_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4806);
    acc = helper_222_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4807);
    acc = helper_222_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4808);
    acc = helper_222_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4809);
    acc
}

pub fn helper_222_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(222);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6882)
}

pub fn helper_222_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(223);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6883)
}

pub fn helper_222_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(224);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6884)
}

pub fn helper_222_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(225);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6885)
}

pub fn helper_222_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(226);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6886)
}

pub fn helper_222_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(227);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6887)
}

pub fn helper_222_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(228);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6888)
}

pub fn helper_222_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(229);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6889)
}

pub fn helper_222_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(230);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6890)
}

pub fn helper_222_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(231);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6891)
}

pub fn helper_222_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(232);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6892)
}

pub fn helper_222_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(233);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6893)
}

pub fn helper_222_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(234);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6894)
}

pub fn helper_222_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(235);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6895)
}

pub fn helper_222_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(236);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6896)
}

pub fn helper_222_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(237);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6897)
}

pub fn helper_222_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(238);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6898)
}

pub fn helper_222_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(239);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6899)
}

pub fn helper_222_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(240);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6900)
}

pub fn helper_222_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(241);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6901)
}

pub fn helper_222_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(242);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6902)
}

pub fn helper_222_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(243);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6903)
}

pub fn helper_222_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(244);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6904)
}

pub fn helper_222_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(245);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6905)
}

pub fn helper_222_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(246);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6906)
}

pub fn helper_222_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(247);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6907)
}

pub fn helper_222_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(248);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6908)
}

pub fn helper_222_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(249);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6909)
}

pub fn helper_222_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(250);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6910)
}

pub fn helper_222_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(251);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6911)
}

pub fn helper_222_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(252);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6912)
}

pub fn helper_222_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(253);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6913)
}

pub fn helper_222_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(254);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6914)
}

pub fn helper_222_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(255);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6915)
}

pub fn helper_222_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(256);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6916)
}

pub fn helper_222_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(257);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6917)
}
