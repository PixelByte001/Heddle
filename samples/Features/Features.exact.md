<!-- exact translation from Lean 4.35.0 -->

## Declaration `parity`

Axioms used: none.

```text
[1] the constant Nat.
[2] the constant String.
[3] for every explicit argument "n" of type [1], the type [2].
The type (statement) of parity is [3].
[4] the constant parity.match_1 at universe levels (1).
[5] the function of one explicit argument "x._@.Features.2325633142._hygCtx._hyg.15" of type [1], returning [2].
[6] [4] applied to [5].
[7] the constant HMod.hMod at universe levels (0, 0, 0).
[8] [7] applied to [1].
[9] [8] applied to [1].
[10] [9] applied to [1].
[11] the constant instHMod at universe levels (0).
[12] [11] applied to [1].
[13] the constant Nat.instMod.
[14] [12] applied to [13].
[15] [10] applied to [14].
[16] the variable bound 0 binders out (0 = nearest).
[17] [15] applied to [16].
[18] the constant OfNat.ofNat at universe levels (0).
[19] [18] applied to [1].
[20] the natural number literal 2.
[21] [19] applied to [20].
[22] the constant instOfNatNat.
[23] [22] applied to [20].
[24] [21] applied to [23].
[25] [17] applied to [24].
[26] [6] applied to [25].
[27] the constant Unit.
[28] the string literal "even".
[29] the function of one explicit argument "_" of type [27], returning [28].
[30] [26] applied to [29].
[31] the string literal "odd".
[32] the function of one explicit argument "x._@.Features.2325633142._hygCtx._hyg.22" of type [1], returning [31].
[33] [30] applied to [32].
[34] the function of one explicit argument "n" of type [1], returning [33].
The value (proof or definition) of parity is [34].
```

## Declaration `Pt`

Axioms used: none.

```text
[1] the universe Sort 1.
The type (statement) of Pt is [1].
```

## Declaration `Pt.add`

Axioms used: none.

```text
[1] the constant Pt.
[2] for every explicit argument "q" of type [1], the type [1].
[3] for every explicit argument "p" of type [1], the type [2].
The type (statement) of Pt.add is [3].
[4] the constant Pt.mk.
[5] the constant HAdd.hAdd at universe levels (0, 0, 0).
[6] the constant Int.
[7] [5] applied to [6].
[8] [7] applied to [6].
[9] [8] applied to [6].
[10] the constant instHAdd at universe levels (0).
[11] [10] applied to [6].
[12] the constant Int.instAdd.
[13] [11] applied to [12].
[14] [9] applied to [13].
[15] the constant Pt.x.
[16] the variable bound 1 binders out (0 = nearest).
[17] [15] applied to [16].
[18] [14] applied to [17].
[19] the variable bound 0 binders out (0 = nearest).
[20] [15] applied to [19].
[21] [18] applied to [20].
[22] [4] applied to [21].
[23] the constant Pt.y.
[24] [23] applied to [16].
[25] [14] applied to [24].
[26] [23] applied to [19].
[27] [25] applied to [26].
[28] [22] applied to [27].
[29] the function of one explicit argument "q" of type [1], returning [28].
[30] the function of one explicit argument "p" of type [1], returning [29].
The value (proof or definition) of Pt.add is [30].
```

## Declaration `poly`

Axioms used: none.

Universe parameters: u, v.

```text
[1] the universe Sort u.
[2] the universe Sort v.
[3] the variable bound 1 binders out (0 = nearest).
[4] for every explicit argument "a._@._internal._hyg.0" of type [3], the type [3].
[5] the variable bound 2 binders out (0 = nearest).
[6] the variable bound 3 binders out (0 = nearest).
[7] the constant Eq at universe levels (u).
[8] the variable bound 4 binders out (0 = nearest).
[9] [7] applied to [8].
[10] [9] applied to [3].
[11] the variable bound 0 binders out (0 = nearest).
[12] [10] applied to [11].
[13] the constant Eq at universe levels (v).
[14] [13] applied to [8].
[15] [6] applied to [5].
[16] [14] applied to [15].
[17] [6] applied to [3].
[18] [16] applied to [17].
[19] for every explicit argument "h" of type [12], the type [18].
[20] for every explicit argument "b" of type [6], the type [19].
[21] for every explicit argument "a" of type [5], the type [20].
[22] for every explicit argument "f" of type [4], the type [21].
[23] for every implicit argument "β" of type [2], the type [22].
[24] for every implicit argument "α" of type [1], the type [23].
The type (statement) of poly is [24].
[25] the constant Eq.ndrec at universe levels (0, u).
[26] the variable bound 5 binders out (0 = nearest).
[27] [25] applied to [26].
[28] [27] applied to [5].
[29] [13] applied to [26].
[30] [8] applied to [6].
[31] [29] applied to [30].
[32] [8] applied to [11].
[33] [31] applied to [32].
[34] the function of one explicit argument "b" of type [26], returning [33].
[35] [28] applied to [34].
[36] the constant Eq.refl at universe levels (v).
[37] [36] applied to [8].
[38] [37] applied to [15].
[39] [35] applied to [38].
[40] [39] applied to [3].
[41] [40] applied to [11].
[42] the function of one explicit argument "h" of type [12], returning [41].
[43] the function of one explicit argument "b" of type [6], returning [42].
[44] the function of one explicit argument "a" of type [5], returning [43].
[45] the function of one explicit argument "f" of type [4], returning [44].
[46] the function of one implicit argument "β" of type [2], returning [45].
[47] the function of one implicit argument "α" of type [1], returning [46].
The value (proof or definition) of poly is [47].
```

## Declaration `em_use`

Axioms used: Classical.choice, Quot.sound, propext.

```text
[1] the universe Sort 0.
[2] the constant Not.
[3] the variable bound 0 binders out (0 = nearest).
[4] [2] applied to [3].
[5] [2] applied to [4].
[6] the variable bound 1 binders out (0 = nearest).
[7] for every explicit argument "a._@._internal._hyg.0" of type [5], the type [6].
[8] for every explicit argument "p" of type [1], the type [7].
The type (statement) of em_use is [8].
[9] the constant Or.elim.
[10] [9] applied to [6].
[11] [2] applied to [6].
[12] [10] applied to [11].
[13] [12] applied to [6].
[14] the constant Classical.em.
[15] [14] applied to [6].
[16] [13] applied to [15].
[17] the constant id at universe levels (0).
[18] [17] applied to [6].
[19] [16] applied to [18].
[20] the constant absurd at universe levels (0).
[21] the variable bound 2 binders out (0 = nearest).
[22] [2] applied to [21].
[23] [20] applied to [22].
[24] [23] applied to [21].
[25] [24] applied to [3].
[26] [25] applied to [6].
[27] the function of one explicit argument "n" of type [11], returning [26].
[28] [19] applied to [27].
[29] the function of one explicit argument "h" of type [5], returning [28].
[30] the function of one explicit argument "p" of type [1], returning [29].
The value (proof or definition) of em_use is [30].
```

## Declaration `Vec`

Axioms used: none.

```text
[1] the universe Sort 1.
[2] the constant Nat.
[3] for every explicit argument "n" of type [2], the type [1].
[4] for every explicit argument "α" of type [1], the type [3].
The type (statement) of Vec is [4].
```

## Declaration `Vec.head`

Axioms used: propext.

```text
[1] the universe Sort 1.
[2] the constant Nat.
[3] the constant Vec.
[4] the variable bound 1 binders out (0 = nearest).
[5] [3] applied to [4].
[6] the constant HAdd.hAdd at universe levels (0, 0, 0).
[7] [6] applied to [2].
[8] [7] applied to [2].
[9] [8] applied to [2].
[10] the constant instHAdd at universe levels (0).
[11] [10] applied to [2].
[12] the constant instAddNat.
[13] [11] applied to [12].
[14] [9] applied to [13].
[15] the variable bound 0 binders out (0 = nearest).
[16] [14] applied to [15].
[17] the constant OfNat.ofNat at universe levels (0).
[18] [17] applied to [2].
[19] the natural number literal 1.
[20] [18] applied to [19].
[21] the constant instOfNatNat.
[22] [21] applied to [19].
[23] [20] applied to [22].
[24] [16] applied to [23].
[25] [5] applied to [24].
[26] the variable bound 2 binders out (0 = nearest).
[27] for every explicit argument "a._@._internal._hyg.0" of type [25], the type [26].
[28] for every implicit argument "n" of type [2], the type [27].
[29] for every implicit argument "α" of type [1], the type [28].
The type (statement) of Vec.head is [29].
[30] the constant Vec.head.match_1 at universe levels (1).
[31] [30] applied to [26].
[32] [31] applied to [4].
[33] [3] applied to [26].
[34] [14] applied to [4].
[35] [34] applied to [23].
[36] [33] applied to [35].
[37] the variable bound 3 binders out (0 = nearest).
[38] the function of one explicit argument "x._@.Features.3139159517._hygCtx.15.Features.3139159517._hygCtx._hyg.26" of type [36], returning [37].
[39] [32] applied to [38].
[40] [39] applied to [15].
[41] [3] applied to [37].
[42] [41] applied to [26].
[43] the function of one explicit argument "a._@._internal.0.Features.3139159517._hygCtx._hyg.34" of type [42], returning [4].
[44] the function of one explicit argument "a" of type [26], returning [43].
[45] [40] applied to [44].
[46] the function of one explicit argument "x._@.Features.3139159517._hygCtx._hyg.15" of type [25], returning [45].
[47] the function of one implicit argument "n" of type [2], returning [46].
[48] the function of one implicit argument "α" of type [1], returning [47].
The value (proof or definition) of Vec.head is [48].
```

## Declaration `by_decide`

Axioms used: none.

```text
[1] the constant Nat.
[2] the constant LT.lt at universe levels (0).
[3] [2] applied to [1].
[4] the constant instLTNat.
[5] [3] applied to [4].
[6] the variable bound 0 binders out (0 = nearest).
[7] [5] applied to [6].
[8] the constant OfNat.ofNat at universe levels (0).
[9] [8] applied to [1].
[10] the natural number literal 5.
[11] [9] applied to [10].
[12] the constant instOfNatNat.
[13] [12] applied to [10].
[14] [11] applied to [13].
[15] [7] applied to [14].
[16] the constant HMul.hMul at universe levels (0, 0, 0).
[17] [16] applied to [1].
[18] [17] applied to [1].
[19] [18] applied to [1].
[20] the constant instHMul at universe levels (0).
[21] [20] applied to [1].
[22] the constant instMulNat.
[23] [21] applied to [22].
[24] [19] applied to [23].
[25] the variable bound 1 binders out (0 = nearest).
[26] [24] applied to [25].
[27] [26] applied to [25].
[28] [5] applied to [27].
[29] the natural number literal 25.
[30] [9] applied to [29].
[31] [12] applied to [29].
[32] [30] applied to [31].
[33] [28] applied to [32].
[34] for every explicit argument "a._@._internal._hyg.0" of type [15], the type [33].
[35] for every explicit argument "n" of type [1], the type [34].
The type (statement) of by_decide is [35].
[36] the constant of_decide_eq_true.
[37] [36] applied to [35].
[38] the constant Nat.decidableBallLT.
[39] [38] applied to [14].
[40] the function of one explicit argument "a._@._internal._hyg.0" of type [15], returning [33].
[41] the function of one explicit argument "n" of type [1], returning [40].
[42] [39] applied to [41].
[43] the constant Nat.decLt.
[44] [24] applied to [6].
[45] [44] applied to [6].
[46] [43] applied to [45].
[47] [46] applied to [32].
[48] the function of one explicit argument "n" of type [1], returning [47].
[49] [48] applied to [25].
[50] the function of one explicit argument "h" of type [15], returning [49].
[51] the function of one explicit argument "n" of type [1], returning [50].
[52] [42] applied to [51].
[53] [37] applied to [52].
[54] the constant id at universe levels (0).
[55] the constant Eq at universe levels (1).
[56] the constant Bool.
[57] [55] applied to [56].
[58] the constant Decidable.decide.
[59] [58] applied to [35].
[60] [59] applied to [52].
[61] [57] applied to [60].
[62] the constant Bool.true.
[63] [61] applied to [62].
[64] [54] applied to [63].
[65] the constant Eq.refl at universe levels (1).
[66] [65] applied to [56].
[67] [66] applied to [62].
[68] [64] applied to [67].
[69] [53] applied to [68].
The value (proof or definition) of by_decide is [69].
```

## Declaration `Magma`

Axioms used: none.

Universe parameters: u.

```text
[1] the universe Sort (u+1).
[2] for every explicit argument "α" of type [1], the type [1].
The type (statement) of Magma is [2].
```

## Declaration `CommMagma`

Axioms used: none.

Universe parameters: u.

```text
[1] the universe Sort (u+1).
[2] for every explicit argument "α" of type [1], the type [1].
The type (statement) of CommMagma is [2].
```

## Declaration `Point`

Axioms used: Point.

```text
[1] the universe Sort 1.
The type (statement) of Point is [1].
```

## Declaration `origin`

Axioms used: Point, origin.

```text
[1] the constant Point.
The type (statement) of origin is [1].
```

## Declaration `choose_one`

Axioms used: Point, choose_one, origin.

```text
[1] the constant Point.
[2] the constant Eq at universe levels (1).
[3] [2] applied to [1].
[4] the variable bound 0 binders out (0 = nearest).
[5] [3] applied to [4].
[6] the constant origin.
[7] [5] applied to [6].
[8] for every explicit argument "p" of type [1], the type [7].
The type (statement) of choose_one is [8].
```

## Declaration `uses_axiom`

Axioms used: Point, choose_one, origin.

```text
[1] the constant Point.
[2] the constant Eq at universe levels (1).
[3] [2] applied to [1].
[4] the variable bound 1 binders out (0 = nearest).
[5] [3] applied to [4].
[6] the variable bound 0 binders out (0 = nearest).
[7] [5] applied to [6].
[8] for every explicit argument "q" of type [1], the type [7].
[9] for every explicit argument "p" of type [1], the type [8].
The type (statement) of uses_axiom is [9].
[10] the constant Eq.trans at universe levels (1).
[11] [10] applied to [1].
[12] [11] applied to [4].
[13] the constant origin.
[14] [12] applied to [13].
[15] [14] applied to [6].
[16] the constant choose_one.
[17] [16] applied to [4].
[18] [15] applied to [17].
[19] the constant Eq.symm at universe levels (1).
[20] [19] applied to [1].
[21] [20] applied to [6].
[22] [21] applied to [13].
[23] [16] applied to [6].
[24] [22] applied to [23].
[25] [18] applied to [24].
[26] the function of one explicit argument "q" of type [1], returning [25].
[27] the function of one explicit argument "p" of type [1], returning [26].
The value (proof or definition) of uses_axiom is [27].
```

## Declaration `Even`

Axioms used: none.

```text
[1] the constant Nat.
[2] the universe Sort 0.
[3] for every explicit argument "a._@._internal._hyg.0" of type [1], the type [2].
The type (statement) of Even is [3].
```

## Declaration `Odd`

Axioms used: none.

```text
[1] the constant Nat.
[2] the universe Sort 0.
[3] for every explicit argument "a._@._internal._hyg.0" of type [1], the type [2].
The type (statement) of Odd is [3].
```

## Declaration `odd_one`

Axioms used: none.

```text
[1] the constant Odd.
[2] the constant OfNat.ofNat at universe levels (0).
[3] the constant Nat.
[4] [2] applied to [3].
[5] the natural number literal 1.
[6] [4] applied to [5].
[7] the constant instOfNatNat.
[8] [7] applied to [5].
[9] [6] applied to [8].
[10] [1] applied to [9].
The type (statement) of odd_one is [10].
[11] the constant Odd.succ.
[12] the natural number literal 0.
[13] [4] applied to [12].
[14] [7] applied to [12].
[15] [13] applied to [14].
[16] [11] applied to [15].
[17] the constant Even.zero.
[18] [16] applied to [17].
The value (proof or definition) of odd_one is [18].
```

## Declaration `isEven`

Axioms used: none.

```text
[1] the constant Nat.
[2] the constant Bool.
[3] for every explicit argument "x._@.Init.Prelude.1907163184._hygCtx._hyg.10" of type [1], the type [2].
The type (statement) of isEven is [3].
[4] the constant Nat.brecOn at universe levels (1).
[5] the constant PProd at universe levels (1, 1).
[6] [5] applied to [2].
[7] [6] applied to [2].
[8] the function of one explicit argument "t" of type [1], returning [7].
[9] [4] applied to [8].
[10] the variable bound 0 binders out (0 = nearest).
[11] [9] applied to [10].
[12] the constant Nat.below at universe levels (1).
[13] [12] applied to [8].
[14] [13] applied to [10].
[15] the constant PProd.mk at universe levels (1, 1).
[16] [15] applied to [2].
[17] [16] applied to [2].
[18] the constant isEven._f.
[19] the variable bound 1 binders out (0 = nearest).
[20] [18] applied to [19].
[21] [20] applied to [10].
[22] [17] applied to [21].
[23] the constant isOdd._f.
[24] [23] applied to [19].
[25] [24] applied to [10].
[26] [22] applied to [25].
[27] the function of one explicit argument "f" of type [14], returning [26].
[28] the function of one explicit argument "t" of type [1], returning [27].
[29] [11] applied to [28].
[30] field number 0 (counting from 0) of the PProd structure [29].
[31] the function of one explicit argument "x._@.Features.1926160020._hygCtx._hyg.8" of type [1], returning [30].
The value (proof or definition) of isEven is [31].
```

## Declaration `Parity`

Axioms used: none.

```text
[1] the constant Setoid at universe levels (1).
[2] the constant Nat.
[3] [1] applied to [2].
The type (statement) of Parity is [3].
[4] the constant Setoid.mk at universe levels (1).
[5] [4] applied to [2].
[6] the constant Eq at universe levels (1).
[7] [6] applied to [2].
[8] the constant HMod.hMod at universe levels (0, 0, 0).
[9] [8] applied to [2].
[10] [9] applied to [2].
[11] [10] applied to [2].
[12] the constant instHMod at universe levels (0).
[13] [12] applied to [2].
[14] the constant Nat.instMod.
[15] [13] applied to [14].
[16] [11] applied to [15].
[17] the variable bound 1 binders out (0 = nearest).
[18] [16] applied to [17].
[19] the constant OfNat.ofNat at universe levels (0).
[20] [19] applied to [2].
[21] the natural number literal 2.
[22] [20] applied to [21].
[23] the constant instOfNatNat.
[24] [23] applied to [21].
[25] [22] applied to [24].
[26] [18] applied to [25].
[27] [7] applied to [26].
[28] the variable bound 0 binders out (0 = nearest).
[29] [16] applied to [28].
[30] [29] applied to [25].
[31] [27] applied to [30].
[32] the function of one explicit argument "b" of type [2], returning [31].
[33] the function of one explicit argument "a" of type [2], returning [32].
[34] [5] applied to [33].
[35] the constant Parity._proof_1.
[36] [34] applied to [35].
The value (proof or definition) of Parity is [36].
```

## Declaration `Z2`

Axioms used: none.

```text
[1] the universe Sort 1.
The type (statement) of Z2 is [1].
[2] the constant Quotient at universe levels (1).
[3] the constant Nat.
[4] [2] applied to [3].
[5] the constant Parity.
[6] [4] applied to [5].
The value (proof or definition) of Z2 is [6].
```

## Declaration `Z2.flip`

Axioms used: Quot.sound, propext.

```text
[1] the constant Z2.
[2] for every explicit argument "a._@._internal._hyg.0" of type [1], the type [1].
The type (statement) of Z2.flip is [2].
[3] the constant Quotient.lift at universe levels (1, 1).
[4] the constant Nat.
[5] [3] applied to [4].
[6] [5] applied to [1].
[7] the constant Parity.
[8] [6] applied to [7].
[9] the constant Quotient.mk at universe levels (1).
[10] [9] applied to [4].
[11] [10] applied to [7].
[12] the constant HAdd.hAdd at universe levels (0, 0, 0).
[13] [12] applied to [4].
[14] [13] applied to [4].
[15] [14] applied to [4].
[16] the constant instHAdd at universe levels (0).
[17] [16] applied to [4].
[18] the constant instAddNat.
[19] [17] applied to [18].
[20] [15] applied to [19].
[21] the variable bound 0 binders out (0 = nearest).
[22] [20] applied to [21].
[23] the constant OfNat.ofNat at universe levels (0).
[24] [23] applied to [4].
[25] the natural number literal 1.
[26] [24] applied to [25].
[27] the constant instOfNatNat.
[28] [27] applied to [25].
[29] [26] applied to [28].
[30] [22] applied to [29].
[31] [11] applied to [30].
[32] the function of one explicit argument "n" of type [4], returning [31].
[33] [8] applied to [32].
[34] the constant Z2.flip._proof_2.
[35] [33] applied to [34].
The value (proof or definition) of Z2.flip is [35].
```

## Declaration `secret`

Axioms used: none.

```text
[1] the constant Nat.
The type (statement) of secret is [1].
[2] the constant Inhabited.default at universe levels (1).
[3] [2] applied to [1].
[4] the constant instInhabitedNat.
[5] [3] applied to [4].
The value (proof or definition) of secret is [5].
```

## Declaration `even_two`

Axioms used: none.

```text
[1] the constant Eq at universe levels (1).
[2] the constant Bool.
[3] [1] applied to [2].
[4] the constant isEven.
[5] the constant OfNat.ofNat at universe levels (0).
[6] the constant Nat.
[7] [5] applied to [6].
[8] the natural number literal 2.
[9] [7] applied to [8].
[10] the constant instOfNatNat.
[11] [10] applied to [8].
[12] [9] applied to [11].
[13] [4] applied to [12].
[14] [3] applied to [13].
[15] the constant Bool.true.
[16] [14] applied to [15].
The type (statement) of even_two is [16].
[17] the constant rfl at universe levels (1).
[18] [17] applied to [2].
[19] [18] applied to [13].
The value (proof or definition) of even_two is [19].
```

## Declaration `iff_thing`

Axioms used: none.

```text
[1] the universe Sort 0.
[2] the constant Iff.
[3] the variable bound 1 binders out (0 = nearest).
[4] [2] applied to [3].
[5] the variable bound 0 binders out (0 = nearest).
[6] [4] applied to [5].
[7] the constant Not.
[8] the variable bound 2 binders out (0 = nearest).
[9] [7] applied to [8].
[10] [2] applied to [9].
[11] [7] applied to [3].
[12] [10] applied to [11].
[13] for every explicit argument "h" of type [6], the type [12].
[14] for every implicit argument "b" of type [1], the type [13].
[15] for every implicit argument "a" of type [1], the type [14].
The type (statement) of iff_thing is [15].
[16] the constant Iff.intro.
[17] [16] applied to [9].
[18] [17] applied to [11].
[19] the constant Iff.mpr.
[20] the variable bound 4 binders out (0 = nearest).
[21] [19] applied to [20].
[22] the variable bound 3 binders out (0 = nearest).
[23] [21] applied to [22].
[24] [23] applied to [8].
[25] [24] applied to [5].
[26] [3] applied to [25].
[27] the function of one explicit argument "hq" of type [8], returning [26].
[28] the function of one explicit argument "hp" of type [9], returning [27].
[29] [18] applied to [28].
[30] the constant Iff.mp.
[31] [30] applied to [20].
[32] [31] applied to [22].
[33] [32] applied to [8].
[34] [33] applied to [5].
[35] [3] applied to [34].
[36] the function of one explicit argument "hp" of type [22], returning [35].
[37] the function of one explicit argument "hq" of type [11], returning [36].
[38] [29] applied to [37].
[39] the function of one explicit argument "h" of type [6], returning [38].
[40] the function of one explicit argument "q" of type [1], returning [39].
[41] the function of one explicit argument "p" of type [1], returning [40].
The value (proof or definition) of iff_thing is [41].
```

## Declaration `Infinite`

Axioms used: Classical.choice, Quot.sound, propext.

```text
[1] the constant Nat.
[2] the universe Sort 0.
[3] for every explicit argument "a._@._internal._hyg.0" of type [1], the type [2].
The type (statement) of Infinite is [3].
[4] the constant Lean.Order.lfp_monotone at universe levels (1).
[5] [4] applied to [3].
[6] the constant Lean.Order.instCompleteLatticePi at universe levels (1, 1).
[7] [6] applied to [1].
[8] the constant Lean.Order.ReverseImplicationOrder.
[9] the function of one explicit argument "x" of type [1], returning [8].
[10] [7] applied to [9].
[11] the constant Lean.Order.ReverseImplicationOrder.instCompleteLattice.
[12] the function of one explicit argument "a._@._internal._hyg.0" of type [1], returning [11].
[13] [10] applied to [12].
[14] [5] applied to [13].
[15] the variable bound 1 binders out (0 = nearest).
[16] the constant HAdd.hAdd at universe levels (0, 0, 0).
[17] [16] applied to [1].
[18] [17] applied to [1].
[19] [18] applied to [1].
[20] the constant instHAdd at universe levels (0).
[21] [20] applied to [1].
[22] the constant instAddNat.
[23] [21] applied to [22].
[24] [19] applied to [23].
[25] the variable bound 0 binders out (0 = nearest).
[26] [24] applied to [25].
[27] the constant OfNat.ofNat at universe levels (0).
[28] [27] applied to [1].
[29] the natural number literal 1.
[30] [28] applied to [29].
[31] the constant instOfNatNat.
[32] [31] applied to [29].
[33] [30] applied to [32].
[34] [26] applied to [33].
[35] [15] applied to [34].
[36] the function of one explicit argument "a._@._internal._hyg.0" of type [1], returning [35].
[37] the function of one explicit argument "f._@.Features.1972938746._hygCtx._hyg.31" of type [3], returning [36].
[38] [14] applied to [37].
[39] the constant Infinite._proof_1.
[40] [38] applied to [39].
The value (proof or definition) of Infinite is [40].
```

## Declaration `_private.Features.0.hidden`

Axioms used: propext.

```text
[1] the constant Nat.
[2] the constant Eq at universe levels (1).
[3] [2] applied to [1].
[4] the constant HAdd.hAdd at universe levels (0, 0, 0).
[5] [4] applied to [1].
[6] [5] applied to [1].
[7] [6] applied to [1].
[8] the constant instHAdd at universe levels (0).
[9] [8] applied to [1].
[10] the constant instAddNat.
[11] [9] applied to [10].
[12] [7] applied to [11].
[13] the constant OfNat.ofNat at universe levels (0).
[14] [13] applied to [1].
[15] the natural number literal 0.
[16] [14] applied to [15].
[17] the constant instOfNatNat.
[18] [17] applied to [15].
[19] [16] applied to [18].
[20] [12] applied to [19].
[21] the variable bound 0 binders out (0 = nearest).
[22] [20] applied to [21].
[23] [3] applied to [22].
[24] [23] applied to [21].
[25] for every explicit argument "n" of type [1], the type [24].
The type (statement) of _private.Features.0.hidden is [25].
[26] the constant Nat.recAux at universe levels (0).
[27] the function of one explicit argument "x._@.Init.Data.Nat.Basic.3796370660._hygCtx._hyg.12" of type [1], returning [24].
[28] [26] applied to [27].
[29] the constant of_eq_true.
[30] [3] applied to [19].
[31] [30] applied to [19].
[32] [29] applied to [31].
[33] the constant eq_self at universe levels (1).
[34] [33] applied to [1].
[35] [34] applied to [19].
[36] [32] applied to [35].
[37] [28] applied to [36].
[38] the variable bound 1 binders out (0 = nearest).
[39] [12] applied to [38].
[40] the natural number literal 1.
[41] [14] applied to [40].
[42] [17] applied to [40].
[43] [41] applied to [42].
[44] [39] applied to [43].
[45] [20] applied to [44].
[46] [3] applied to [45].
[47] [46] applied to [44].
[48] [29] applied to [47].
[49] the constant Eq.trans at universe levels (1).
[50] the universe Sort 0.
[51] [49] applied to [50].
[52] [51] applied to [47].
[53] [3] applied to [43].
[54] [53] applied to [43].
[55] [52] applied to [54].
[56] the constant True.
[57] [55] applied to [56].
[58] [3] applied to [44].
[59] [58] applied to [44].
[60] [52] applied to [59].
[61] [60] applied to [54].
[62] the constant congrFun' at universe levels (1, 1).
[63] [62] applied to [1].
[64] [63] applied to [50].
[65] [64] applied to [46].
[66] [65] applied to [58].
[67] the constant congrArg at universe levels (1, 1).
[68] [67] applied to [1].
[69] for every explicit argument "a._@._internal._hyg.0" of type [1], the type [50].
[70] [68] applied to [69].
[71] [70] applied to [45].
[72] [71] applied to [44].
[73] [72] applied to [3].
[74] the constant Nat.zero_add.
[75] [74] applied to [44].
[76] [73] applied to [75].
[77] [66] applied to [76].
[78] [77] applied to [44].
[79] [61] applied to [78].
[80] the constant Nat.add_left_cancel_iff._simp_1.
[81] [80] applied to [43].
[82] [81] applied to [43].
[83] [82] applied to [38].
[84] [79] applied to [83].
[85] [57] applied to [84].
[86] [34] applied to [43].
[87] [85] applied to [86].
[88] [48] applied to [87].
[89] the function of one explicit argument "a._@._internal.0.Features.2889563430._hygCtx._hyg.20" of type [24], returning [88].
[90] the function of one explicit argument "n._@.Features.2889563430._hygCtx._hyg.19" of type [1], returning [89].
[91] [37] applied to [90].
[92] [91] applied to [21].
[93] the function of one explicit argument "n" of type [1], returning [92].
The value (proof or definition) of _private.Features.0.hidden is [93].
```

## Declaration `uses_hidden`

Axioms used: propext.

```text
[1] the constant Nat.
[2] the constant Eq at universe levels (1).
[3] [2] applied to [1].
[4] the constant HAdd.hAdd at universe levels (0, 0, 0).
[5] [4] applied to [1].
[6] [5] applied to [1].
[7] [6] applied to [1].
[8] the constant instHAdd at universe levels (0).
[9] [8] applied to [1].
[10] the constant instAddNat.
[11] [9] applied to [10].
[12] [7] applied to [11].
[13] the constant OfNat.ofNat at universe levels (0).
[14] [13] applied to [1].
[15] the natural number literal 0.
[16] [14] applied to [15].
[17] the constant instOfNatNat.
[18] [17] applied to [15].
[19] [16] applied to [18].
[20] [12] applied to [19].
[21] the variable bound 0 binders out (0 = nearest).
[22] [20] applied to [21].
[23] [20] applied to [22].
[24] [3] applied to [23].
[25] [24] applied to [21].
[26] for every explicit argument "n" of type [1], the type [25].
The type (statement) of uses_hidden is [26].
[27] the constant Eq.mpr at universe levels (0).
[28] [27] applied to [25].
[29] [3] applied to [22].
[30] [29] applied to [21].
[31] [28] applied to [30].
[32] the constant id at universe levels (0).
[33] the universe Sort 0.
[34] [2] applied to [33].
[35] [34] applied to [25].
[36] [35] applied to [30].
[37] [32] applied to [36].
[38] the constant congrArg at universe levels (1, 1).
[39] [38] applied to [1].
[40] [39] applied to [33].
[41] [40] applied to [23].
[42] [41] applied to [22].
[43] [3] applied to [21].
[44] the variable bound 1 binders out (0 = nearest).
[45] [43] applied to [44].
[46] the function of one explicit argument "_a" of type [1], returning [45].
[47] [42] applied to [46].
[48] the constant _private.Features.0.hidden.
[49] [48] applied to [22].
[50] [47] applied to [49].
[51] [37] applied to [50].
[52] [31] applied to [51].
[53] [27] applied to [30].
[54] [43] applied to [21].
[55] [53] applied to [54].
[56] [34] applied to [30].
[57] [56] applied to [54].
[58] [32] applied to [57].
[59] [40] applied to [22].
[60] [59] applied to [21].
[61] [60] applied to [46].
[62] [48] applied to [21].
[63] [61] applied to [62].
[64] [58] applied to [63].
[65] [55] applied to [64].
[66] the constant Eq.refl at universe levels (1).
[67] [66] applied to [1].
[68] [67] applied to [21].
[69] [65] applied to [68].
[70] [52] applied to [69].
[71] the function of one explicit argument "n" of type [1], returning [70].
The value (proof or definition) of uses_hidden is [71].
```

## Declaration `Z2.flip_flip`

Axioms used: Quot.sound, propext.

```text
[1] the constant Z2.
[2] the constant Eq at universe levels (1).
[3] [2] applied to [1].
[4] the constant Z2.flip.
[5] the variable bound 0 binders out (0 = nearest).
[6] [4] applied to [5].
[7] [4] applied to [6].
[8] [3] applied to [7].
[9] [8] applied to [5].
[10] for every explicit argument "z" of type [1], the type [9].
The type (statement) of Z2.flip_flip is [10].
[11] the constant Quotient.ind at universe levels (1).
[12] the constant Nat.
[13] [11] applied to [12].
[14] the constant Parity.
[15] [13] applied to [14].
[16] the function of one explicit argument "z" of type [1], returning [9].
[17] [15] applied to [16].
[18] the constant Quotient.sound at universe levels (1).
[19] [18] applied to [12].
[20] [19] applied to [14].
[21] the constant HAdd.hAdd at universe levels (0, 0, 0).
[22] [21] applied to [12].
[23] [22] applied to [12].
[24] [23] applied to [12].
[25] the constant instHAdd at universe levels (0).
[26] [25] applied to [12].
[27] the constant instAddNat.
[28] [26] applied to [27].
[29] [24] applied to [28].
[30] [29] applied to [5].
[31] the constant OfNat.ofNat at universe levels (0).
[32] [31] applied to [12].
[33] the natural number literal 1.
[34] [32] applied to [33].
[35] the constant instOfNatNat.
[36] [35] applied to [33].
[37] [34] applied to [36].
[38] [30] applied to [37].
[39] [29] applied to [38].
[40] [39] applied to [37].
[41] [20] applied to [40].
[42] [41] applied to [5].
[43] [2] applied to [12].
[44] the constant HMod.hMod at universe levels (0, 0, 0).
[45] [44] applied to [12].
[46] [45] applied to [12].
[47] [46] applied to [12].
[48] the constant instHMod at universe levels (0).
[49] [48] applied to [12].
[50] the constant Nat.instMod.
[51] [49] applied to [50].
[52] [47] applied to [51].
[53] [52] applied to [40].
[54] the natural number literal 2.
[55] [32] applied to [54].
[56] [35] applied to [54].
[57] [55] applied to [56].
[58] [53] applied to [57].
[59] [43] applied to [58].
[60] [52] applied to [5].
[61] [60] applied to [57].
[62] [59] applied to [61].
[63] the constant Decidable.byContradiction.
[64] [63] applied to [62].
[65] the constant instDecidableEqNat.
[66] [65] applied to [58].
[67] [66] applied to [61].
[68] [64] applied to [67].
[69] the constant Not.
[70] [69] applied to [62].
[71] the constant Z2.flip_flip._proof_1_1.
[72] the variable bound 1 binders out (0 = nearest).
[73] [71] applied to [72].
[74] [73] applied to [5].
[75] the function of one explicit argument "a._@._internal.0.Features.202176086._hygCtx._hyg.47" of type [70], returning [74].
[76] [68] applied to [75].
[77] letting "this" of type [62] be [76], the term [5].
[78] [42] applied to [77].
[79] the function of one explicit argument "n" of type [12], returning [78].
[80] [17] applied to [79].
[81] [80] applied to [5].
[82] the function of one explicit argument "z" of type [1], returning [81].
The value (proof or definition) of Z2.flip_flip is [82].
```

## Declaration `instDecidableEqPt.decEq`

Axioms used: none.

```text
[1] the constant Pt.
[2] the constant Decidable.
[3] the constant Eq at universe levels (1).
[4] [3] applied to [1].
[5] the variable bound 1 binders out (0 = nearest).
[6] [4] applied to [5].
[7] the variable bound 0 binders out (0 = nearest).
[8] [6] applied to [7].
[9] [2] applied to [8].
[10] for every explicit argument "x._@.Features.3744111921._hygCtx._hyg.13" of type [1], the type [9].
[11] for every explicit argument "x._@.Features.3744111921._hygCtx._hyg.12" of type [1], the type [10].
The type (statement) of instDecidableEqPt.decEq is [11].
[12] the constant instDecidableEqPt.decEq.match_1 at universe levels (1).
[13] the function of one explicit argument "x._@.Features.3744111921._hygCtx.13.Features.18944134._hygCtx._hyg.18" of type [1], returning [9].
[14] the function of one explicit argument "x._@.Features.3744111921._hygCtx.12.Features.18944134._hygCtx._hyg.16" of type [1], returning [13].
[15] [12] applied to [14].
[16] [15] applied to [5].
[17] [16] applied to [7].
[18] the constant Int.
[19] the constant dite at universe levels (1).
[20] the constant Pt.mk.
[21] the variable bound 3 binders out (0 = nearest).
[22] [20] applied to [21].
[23] the variable bound 2 binders out (0 = nearest).
[24] [22] applied to [23].
[25] [4] applied to [24].
[26] [20] applied to [5].
[27] [26] applied to [7].
[28] [25] applied to [27].
[29] [2] applied to [28].
[30] [19] applied to [29].
[31] [3] applied to [18].
[32] [31] applied to [21].
[33] [32] applied to [5].
[34] [30] applied to [33].
[35] the constant Int.instDecidableEq.
[36] [35] applied to [21].
[37] [36] applied to [5].
[38] [34] applied to [37].
[39] the constant Eq.ndrec at universe levels (1, 1).
[40] [39] applied to [18].
[41] the variable bound 4 binders out (0 = nearest).
[42] [40] applied to [41].
[43] the variable bound 5 binders out (0 = nearest).
[44] [20] applied to [43].
[45] [44] applied to [41].
[46] [4] applied to [45].
[47] [20] applied to [7].
[48] [47] applied to [23].
[49] [46] applied to [48].
[50] [2] applied to [49].
[51] the function of one explicit argument "b._@.Features.3744111921._hygCtx._hyg.15" of type [18], returning [50].
[52] [42] applied to [51].
[53] [20] applied to [41].
[54] [53] applied to [21].
[55] [4] applied to [54].
[56] [53] applied to [5].
[57] [55] applied to [56].
[58] [2] applied to [57].
[59] [19] applied to [58].
[60] [59] applied to [33].
[61] [60] applied to [37].
[62] the variable bound 6 binders out (0 = nearest).
[63] [20] applied to [62].
[64] [63] applied to [43].
[65] [4] applied to [64].
[66] [63] applied to [7].
[67] [65] applied to [66].
[68] [2] applied to [67].
[69] the function of one explicit argument "b._@.Features.3744111921._hygCtx._hyg.17" of type [18], returning [68].
[70] [42] applied to [69].
[71] the constant Decidable.isTrue.
[72] [46] applied to [45].
[73] [71] applied to [72].
[74] the constant instDecidableEqPt.decEq._proof_1.
[75] [74] applied to [43].
[76] [75] applied to [41].
[77] [73] applied to [76].
[78] [70] applied to [77].
[79] [78] applied to [23].
[80] [79] applied to [7].
[81] the function of one explicit argument "h._@.Features.3744111921._hygCtx._hyg.19" of type [33], returning [80].
[82] [61] applied to [81].
[83] the constant Not.
[84] [83] applied to [33].
[85] the constant Decidable.isFalse.
[86] [44] applied to [23].
[87] [46] applied to [86].
[88] [85] applied to [87].
[89] the constant instDecidableEqPt.decEq._proof_2.
[90] [89] applied to [43].
[91] [90] applied to [41].
[92] [91] applied to [23].
[93] [92] applied to [7].
[94] [88] applied to [93].
[95] the function of one explicit argument "h._@.Features.3744111921._hygCtx._hyg.19" of type [84], returning [94].
[96] [82] applied to [95].
[97] [52] applied to [96].
[98] [97] applied to [23].
[99] [98] applied to [7].
[100] the function of one explicit argument "h._@.Features.3744111921._hygCtx._hyg.18" of type [33], returning [99].
[101] [38] applied to [100].
[102] [20] applied to [23].
[103] [102] applied to [5].
[104] [55] applied to [103].
[105] [85] applied to [104].
[106] the constant instDecidableEqPt.decEq._proof_3.
[107] [106] applied to [41].
[108] [107] applied to [21].
[109] [108] applied to [23].
[110] [109] applied to [5].
[111] [110] applied to [7].
[112] [105] applied to [111].
[113] the function of one explicit argument "h._@.Features.3744111921._hygCtx._hyg.18" of type [84], returning [112].
[114] [101] applied to [113].
[115] the function of one explicit argument "b._@.Features.3744111921._hygCtx._hyg.17" of type [18], returning [114].
[116] the function of one explicit argument "b._@.Features.3744111921._hygCtx._hyg.15" of type [18], returning [115].
[117] the function of one explicit argument "a._@.Features.3744111921._hygCtx._hyg.16" of type [18], returning [116].
[118] the function of one explicit argument "a._@.Features.3744111921._hygCtx._hyg.14" of type [18], returning [117].
[119] [17] applied to [118].
[120] the function of one explicit argument "x._@.Features.3744111921._hygCtx._hyg.13" of type [1], returning [119].
[121] the function of one explicit argument "x._@.Features.3744111921._hygCtx._hyg.12" of type [1], returning [120].
The value (proof or definition) of instDecidableEqPt.decEq is [121].
```

## Declaration `instDecidableEqPt`

Axioms used: none.

```text
[1] the constant DecidableEq at universe levels (1).
[2] the constant Pt.
[3] [1] applied to [2].
The type (statement) of instDecidableEqPt is [3].
[4] the constant instDecidableEqPt.decEq.
The value (proof or definition) of instDecidableEqPt is [4].
```

## Declaration `B.f`

Axioms used: none.

```text
[1] the constant Nat.
[2] for every explicit argument "n" of type [1], the type [1].
The type (statement) of B.f is [2].
[3] the constant HAdd.hAdd at universe levels (0, 0, 0).
[4] [3] applied to [1].
[5] [4] applied to [1].
[6] [5] applied to [1].
[7] the constant instHAdd at universe levels (0).
[8] [7] applied to [1].
[9] the constant instAddNat.
[10] [8] applied to [9].
[11] [6] applied to [10].
[12] the variable bound 0 binders out (0 = nearest).
[13] [11] applied to [12].
[14] the constant OfNat.ofNat at universe levels (0).
[15] [14] applied to [1].
[16] the natural number literal 2.
[17] [15] applied to [16].
[18] the constant instOfNatNat.
[19] [18] applied to [16].
[20] [17] applied to [19].
[21] [13] applied to [20].
[22] the function of one explicit argument "n" of type [1], returning [21].
The value (proof or definition) of B.f is [22].
```

## Declaration `unicode_names`

Axioms used: Quot.sound, propext.

```text
[1] the constant Nat.
[2] the constant Eq at universe levels (1).
[3] [2] applied to [1].
[4] the constant HAdd.hAdd at universe levels (0, 0, 0).
[5] [4] applied to [1].
[6] [5] applied to [1].
[7] [6] applied to [1].
[8] the constant instHAdd at universe levels (0).
[9] [8] applied to [1].
[10] the constant instAddNat.
[11] [9] applied to [10].
[12] [7] applied to [11].
[13] the variable bound 2 binders out (0 = nearest).
[14] [12] applied to [13].
[15] the variable bound 1 binders out (0 = nearest).
[16] [14] applied to [15].
[17] [12] applied to [16].
[18] the variable bound 0 binders out (0 = nearest).
[19] [17] applied to [18].
[20] [3] applied to [19].
[21] [12] applied to [18].
[22] [21] applied to [15].
[23] [12] applied to [22].
[24] [23] applied to [13].
[25] [20] applied to [24].
[26] for every explicit argument "ℓ'" of type [1], the type [25].
[27] for every explicit argument "«weird name»" of type [1], the type [26].
[28] for every explicit argument "α₁" of type [1], the type [27].
The type (statement) of unicode_names is [28].
[29] the constant Decidable.byContradiction.
[30] [29] applied to [25].
[31] the constant instDecidableEqNat.
[32] [31] applied to [19].
[33] [32] applied to [24].
[34] [30] applied to [33].
[35] the constant Not.
[36] [35] applied to [25].
[37] the constant unicode_names._proof_1_1.
[38] the variable bound 3 binders out (0 = nearest).
[39] [37] applied to [38].
[40] [39] applied to [13].
[41] [40] applied to [15].
[42] [41] applied to [18].
[43] the function of one explicit argument "a._@._internal.0.Features.669139743._hygCtx._hyg.22" of type [36], returning [42].
[44] [34] applied to [43].
[45] the function of one explicit argument "ℓ'" of type [1], returning [44].
[46] the function of one explicit argument "«weird name»" of type [1], returning [45].
[47] the function of one explicit argument "α₁" of type [1], returning [46].
The value (proof or definition) of unicode_names is [47].
```

## Declaration `Vec'`

Axioms used: none.

```text
[1] the universe Sort 1.
[2] the constant Nat.
[3] for every explicit argument "n" of type [2], the type [1].
[4] for every explicit argument "α" of type [1], the type [3].
The type (statement) of Vec' is [4].
[5] the constant Nat.brecOn at universe levels (2).
[6] the function of one explicit argument "x._@.Features.4199705662._hygCtx._hyg.6" of type [2], returning [1].
[7] [5] applied to [6].
[8] the variable bound 0 binders out (0 = nearest).
[9] [7] applied to [8].
[10] the constant Vec'._f.
[11] the variable bound 1 binders out (0 = nearest).
[12] [10] applied to [11].
[13] [9] applied to [12].
[14] the function of one explicit argument "x._@.Features.4199705662._hygCtx._hyg.6" of type [2], returning [13].
[15] the function of one explicit argument "α" of type [1], returning [14].
The value (proof or definition) of Vec' is [15].
```

## Declaration `loop`

Axioms used: none.

```text
[1] the constant Nat.
[2] for every explicit argument "n" of type [1], the type [1].
The type (statement) of loop is [2].
[3] the constant Inhabited at universe levels (1).
[4] [3] applied to [1].
[5] the constant Inhabited.mk at universe levels (1).
[6] [5] applied to [1].
[7] the variable bound 0 binders out (0 = nearest).
[8] [6] applied to [7].
[9] the constant Inhabited.default at universe levels (1).
[10] [9] applied to [1].
[11] [10] applied to [7].
[12] letting "inst" of type [4] be [8], the term [11].
[13] the function of one explicit argument "n" of type [1], returning [12].
The value (proof or definition) of loop is [13].
```

## Declaration `op_comm4`

Axioms used: none.

Universe parameters: u_1.

```text
[1] the universe Sort (u_1+1).
[2] the constant CommMagma at universe levels (u_1).
[3] the variable bound 0 binders out (0 = nearest).
[4] [2] applied to [3].
[5] the variable bound 1 binders out (0 = nearest).
[6] the variable bound 2 binders out (0 = nearest).
[7] the variable bound 3 binders out (0 = nearest).
[8] the variable bound 4 binders out (0 = nearest).
[9] the constant Eq at universe levels ((u_1+1)).
[10] the variable bound 5 binders out (0 = nearest).
[11] [9] applied to [10].
[12] the constant Magma.op at universe levels (u_1).
[13] [12] applied to [10].
[14] the constant CommMagma.toMagma at universe levels (u_1).
[15] [14] applied to [10].
[16] [15] applied to [8].
[17] [13] applied to [16].
[18] [17] applied to [7].
[19] [18] applied to [6].
[20] [17] applied to [19].
[21] [17] applied to [5].
[22] [21] applied to [3].
[23] [20] applied to [22].
[24] [11] applied to [23].
[25] [17] applied to [3].
[26] [25] applied to [5].
[27] [17] applied to [26].
[28] [17] applied to [6].
[29] [28] applied to [7].
[30] [27] applied to [29].
[31] [24] applied to [30].
[32] for every explicit argument "d" of type [8], the type [31].
[33] for every explicit argument "c" of type [7], the type [32].
[34] for every explicit argument "b" of type [6], the type [33].
[35] for every explicit argument "a" of type [5], the type [34].
[36] for every instance argument "inst._@.Features.1903891547._hygCtx._hyg.3" of type [4], the type [35].
[37] for every implicit argument "α" of type [1], the type [36].
The type (statement) of op_comm4 is [37].
[38] the constant Eq.mpr at universe levels (0).
[39] [38] applied to [31].
[40] [17] applied to [22].
[41] [40] applied to [19].
[42] [11] applied to [41].
[43] [42] applied to [30].
[44] [39] applied to [43].
[45] the constant id at universe levels (0).
[46] the constant Eq at universe levels (1).
[47] the universe Sort 0.
[48] [46] applied to [47].
[49] [48] applied to [31].
[50] [49] applied to [43].
[51] [45] applied to [50].
[52] the constant congrArg at universe levels ((u_1+1), 1).
[53] [52] applied to [10].
[54] [53] applied to [47].
[55] [54] applied to [23].
[56] [55] applied to [41].
[57] the variable bound 6 binders out (0 = nearest).
[58] [9] applied to [57].
[59] [58] applied to [3].
[60] [12] applied to [57].
[61] [14] applied to [57].
[62] [61] applied to [10].
[63] [60] applied to [62].
[64] [63] applied to [5].
[65] [64] applied to [6].
[66] [63] applied to [65].
[67] [63] applied to [7].
[68] [67] applied to [8].
[69] [66] applied to [68].
[70] [59] applied to [69].
[71] the function of one explicit argument "_a" of type [10], returning [70].
[72] [56] applied to [71].
[73] the constant CommMagma.comm at universe levels (u_1).
[74] [73] applied to [10].
[75] [74] applied to [8].
[76] [75] applied to [19].
[77] [76] applied to [22].
[78] [72] applied to [77].
[79] [51] applied to [78].
[80] [44] applied to [79].
[81] [38] applied to [43].
[82] [27] applied to [19].
[83] [11] applied to [82].
[84] [83] applied to [30].
[85] [81] applied to [84].
[86] [48] applied to [43].
[87] [86] applied to [84].
[88] [45] applied to [87].
[89] [54] applied to [22].
[90] [89] applied to [26].
[91] [63] applied to [3].
[92] [63] applied to [8].
[93] [92] applied to [7].
[94] [91] applied to [93].
[95] [58] applied to [94].
[96] [95] applied to [69].
[97] the function of one explicit argument "_a" of type [10], returning [96].
[98] [90] applied to [97].
[99] [75] applied to [5].
[100] [99] applied to [3].
[101] [98] applied to [100].
[102] [88] applied to [101].
[103] [85] applied to [102].
[104] [38] applied to [84].
[105] [11] applied to [30].
[106] [105] applied to [30].
[107] [104] applied to [106].
[108] [48] applied to [84].
[109] [108] applied to [106].
[110] [45] applied to [109].
[111] [54] applied to [19].
[112] [111] applied to [29].
[113] [66] applied to [3].
[114] [58] applied to [113].
[115] [114] applied to [69].
[116] the function of one explicit argument "_a" of type [10], returning [115].
[117] [112] applied to [116].
[118] [75] applied to [7].
[119] [118] applied to [6].
[120] [117] applied to [119].
[121] [110] applied to [120].
[122] [107] applied to [121].
[123] the constant Eq.refl at universe levels ((u_1+1)).
[124] [123] applied to [10].
[125] [124] applied to [30].
[126] [122] applied to [125].
[127] [103] applied to [126].
[128] [80] applied to [127].
[129] the function of one explicit argument "d" of type [8], returning [128].
[130] the function of one explicit argument "c" of type [7], returning [129].
[131] the function of one explicit argument "b" of type [6], returning [130].
[132] the function of one explicit argument "a" of type [5], returning [131].
[133] the function of one instance argument "inst._@.Features.1903891547._hygCtx._hyg.3" of type [4], returning [132].
[134] the function of one implicit argument "α" of type [1], returning [133].
The value (proof or definition) of op_comm4 is [134].
```

## Declaration `half`

Axioms used: none.

```text
[1] the constant Nat.
[2] for every explicit argument "n" of type [1], the type [1].
The type (statement) of half is [2].
[3] the constant Nat.brecOn at universe levels (1).
[4] the function of one explicit argument "x._@.Init.Prelude.427477602._hygCtx._hyg.10" of type [1], returning [1].
[5] [3] applied to [4].
[6] the variable bound 0 binders out (0 = nearest).
[7] [5] applied to [6].
[8] the constant half._f.
[9] [7] applied to [8].
[10] the function of one explicit argument "x._@.Features.1294952987._hygCtx._hyg.5" of type [1], returning [9].
The value (proof or definition) of half is [10].
```

## Declaration `Infinite.step`

Axioms used: Classical.choice, Quot.sound, propext.

```text
[1] the constant Nat.
[2] the constant Infinite.
[3] the constant HAdd.hAdd at universe levels (0, 0, 0).
[4] [3] applied to [1].
[5] [4] applied to [1].
[6] [5] applied to [1].
[7] the constant instHAdd at universe levels (0).
[8] [7] applied to [1].
[9] the constant instAddNat.
[10] [8] applied to [9].
[11] [6] applied to [10].
[12] the variable bound 0 binders out (0 = nearest).
[13] [11] applied to [12].
[14] the constant OfNat.ofNat at universe levels (0).
[15] [14] applied to [1].
[16] the natural number literal 1.
[17] [15] applied to [16].
[18] the constant instOfNatNat.
[19] [18] applied to [16].
[20] [17] applied to [19].
[21] [13] applied to [20].
[22] [2] applied to [21].
[23] the variable bound 1 binders out (0 = nearest).
[24] [2] applied to [23].
[25] for every explicit argument "a._@._internal._hyg.0" of type [22], the type [24].
[26] for every explicit argument "n" of type [1], the type [25].
The type (statement) of Infinite.step is [26].
[27] the constant Eq.mpr at universe levels (0).
[28] [27] applied to [24].
[29] the constant Infinite._functor.
[30] [29] applied to [2].
[31] [30] applied to [23].
[32] [28] applied to [31].
[33] the constant id at universe levels (0).
[34] the constant Eq at universe levels (1).
[35] the universe Sort 0.
[36] [34] applied to [35].
[37] [36] applied to [24].
[38] [37] applied to [31].
[39] [33] applied to [38].
[40] the constant congrArg at universe levels (1, 1).
[41] [40] applied to [35].
[42] [41] applied to [35].
[43] [42] applied to [24].
[44] [43] applied to [31].
[45] the function of one explicit argument "p" of type [35], returning [12].
[46] [44] applied to [45].
[47] the constant Infinite.functor_unfold.
[48] [47] applied to [23].
[49] [46] applied to [48].
[50] [39] applied to [49].
[51] [32] applied to [50].
[52] the constant Infinite._functor.step.
[53] [52] applied to [2].
[54] [53] applied to [23].
[55] [54] applied to [12].
[56] [51] applied to [55].
[57] the function of one explicit argument "a._@._internal._hyg.0" of type [22], returning [56].
[58] the function of one explicit argument "n" of type [1], returning [57].
The value (proof or definition) of Infinite.step is [58].
```

## Declaration `subtype_thing`

Axioms used: none.

```text
[1] the constant Subtype at universe levels (1).
[2] the constant Nat.
[3] [1] applied to [2].
[4] the constant GT.gt at universe levels (0).
[5] [4] applied to [2].
[6] the constant instLTNat.
[7] [5] applied to [6].
[8] the variable bound 0 binders out (0 = nearest).
[9] [7] applied to [8].
[10] the constant OfNat.ofNat at universe levels (0).
[11] [10] applied to [2].
[12] the natural number literal 3.
[13] [11] applied to [12].
[14] the constant instOfNatNat.
[15] [14] applied to [12].
[16] [13] applied to [15].
[17] [9] applied to [16].
[18] the function of one explicit argument "n" of type [2], returning [17].
[19] [3] applied to [18].
[20] the constant Subtype.val at universe levels (1).
[21] [20] applied to [2].
[22] [21] applied to [18].
[23] [22] applied to [8].
[24] [7] applied to [23].
[25] the natural number literal 1.
[26] [11] applied to [25].
[27] [14] applied to [25].
[28] [26] applied to [27].
[29] [24] applied to [28].
[30] for every explicit argument "x" of type [19], the type [29].
The type (statement) of subtype_thing is [30].
[31] the constant Nat.lt_trans.
[32] [31] applied to [28].
[33] [32] applied to [16].
[34] [33] applied to [23].
[35] the constant of_decide_eq_true.
[36] the constant LT.lt at universe levels (0).
[37] [36] applied to [2].
[38] [37] applied to [6].
[39] [38] applied to [28].
[40] [39] applied to [16].
[41] [35] applied to [40].
[42] the constant Nat.decLt.
[43] [42] applied to [28].
[44] [43] applied to [16].
[45] [41] applied to [44].
[46] the constant id at universe levels (0).
[47] the constant Eq at universe levels (1).
[48] the constant Bool.
[49] [47] applied to [48].
[50] the constant Decidable.decide.
[51] [50] applied to [40].
[52] [51] applied to [44].
[53] [49] applied to [52].
[54] the constant Bool.true.
[55] [53] applied to [54].
[56] [46] applied to [55].
[57] the constant Eq.refl at universe levels (1).
[58] [57] applied to [48].
[59] [58] applied to [54].
[60] [56] applied to [59].
[61] [45] applied to [60].
[62] [34] applied to [61].
[63] the constant Subtype.property at universe levels (1).
[64] [63] applied to [2].
[65] [64] applied to [18].
[66] [65] applied to [8].
[67] [62] applied to [66].
[68] the function of one explicit argument "x" of type [19], returning [67].
The value (proof or definition) of subtype_thing is [68].
```

## Declaration `Vec.sum`

Axioms used: none.

```text
[1] the constant Nat.
[2] the constant Vec.
[3] [2] applied to [1].
[4] the variable bound 0 binders out (0 = nearest).
[5] [3] applied to [4].
[6] for every explicit argument "a._@._internal._hyg.0" of type [5], the type [1].
[7] for every implicit argument "n" of type [1], the type [6].
The type (statement) of Vec.sum is [7].
[8] the constant Vec.brecOn at universe levels (1).
[9] [8] applied to [1].
[10] the function of one explicit argument "x._@.Features.2803572646._hygCtx._hyg.10" of type [5], returning [1].
[11] the function of one explicit argument "x._@.Features.2803572646._hygCtx._hyg.9" of type [1], returning [10].
[12] [9] applied to [11].
[13] the variable bound 1 binders out (0 = nearest).
[14] [12] applied to [13].
[15] [14] applied to [4].
[16] the constant Vec.sum._f.
[17] [15] applied to [16].
[18] the function of one explicit argument "x._@.Features.2803572646._hygCtx._hyg.10" of type [5], returning [17].
[19] the function of one explicit argument "x._@.Features.2803572646._hygCtx._hyg.9" of type [1], returning [18].
The value (proof or definition) of Vec.sum is [19].
```

## Declaration `Empty'`

Axioms used: none.

```text
[1] the universe Sort 1.
The type (statement) of Empty' is [1].
```

## Declaration `Empty'.elim`

Axioms used: none.

Universe parameters: u.

```text
[1] the universe Sort u.
[2] the constant Empty'.
[3] the variable bound 1 binders out (0 = nearest).
[4] for every explicit argument "a._@._internal._hyg.0" of type [2], the type [3].
[5] for every implicit argument "α" of type [1], the type [4].
The type (statement) of Empty'.elim is [5].
[6] the constant Empty'.elim.match_1 at universe levels (u).
[7] the variable bound 2 binders out (0 = nearest).
[8] the function of one explicit argument "e._@.Features.2135250726._hygCtx._hyg.12" of type [2], returning [7].
[9] [6] applied to [8].
[10] the variable bound 0 binders out (0 = nearest).
[11] [9] applied to [10].
[12] the function of one explicit argument "e" of type [2], returning [11].
[13] the function of one implicit argument "α" of type [1], returning [12].
The value (proof or definition) of Empty'.elim is [13].
```

## Declaration `let_have`

Axioms used: Quot.sound, propext.

```text
[1] the constant Nat.
[2] the constant Exists at universe levels (1).
[3] [2] applied to [1].
[4] the constant And.
[5] the constant GT.gt at universe levels (0).
[6] [5] applied to [1].
[7] the constant instLTNat.
[8] [6] applied to [7].
[9] the variable bound 0 binders out (0 = nearest).
[10] [8] applied to [9].
[11] the variable bound 1 binders out (0 = nearest).
[12] [10] applied to [11].
[13] [4] applied to [12].
[14] the constant Eq at universe levels (1).
[15] [14] applied to [1].
[16] the constant HMod.hMod at universe levels (0, 0, 0).
[17] [16] applied to [1].
[18] [17] applied to [1].
[19] [18] applied to [1].
[20] the constant instHMod at universe levels (0).
[21] [20] applied to [1].
[22] the constant Nat.instMod.
[23] [21] applied to [22].
[24] [19] applied to [23].
[25] [24] applied to [9].
[26] the constant OfNat.ofNat at universe levels (0).
[27] [26] applied to [1].
[28] the natural number literal 2.
[29] [27] applied to [28].
[30] the constant instOfNatNat.
[31] [30] applied to [28].
[32] [29] applied to [31].
[33] [25] applied to [32].
[34] [15] applied to [33].
[35] the natural number literal 0.
[36] [27] applied to [35].
[37] [30] applied to [35].
[38] [36] applied to [37].
[39] [34] applied to [38].
[40] [13] applied to [39].
[41] the function of one explicit argument "m" of type [1], returning [40].
[42] [3] applied to [41].
[43] for every explicit argument "n" of type [1], the type [42].
The type (statement) of let_have is [43].
[44] the constant HAdd.hAdd at universe levels (0, 0, 0).
[45] [44] applied to [1].
[46] [45] applied to [1].
[47] [46] applied to [1].
[48] the constant instHAdd at universe levels (0).
[49] [48] applied to [1].
[50] the constant instAddNat.
[51] [49] applied to [50].
[52] [47] applied to [51].
[53] the constant HMul.hMul at universe levels (0, 0, 0).
[54] [53] applied to [1].
[55] [54] applied to [1].
[56] [55] applied to [1].
[57] the constant instHMul at universe levels (0).
[58] [57] applied to [1].
[59] the constant instMulNat.
[60] [58] applied to [59].
[61] [56] applied to [60].
[62] [61] applied to [32].
[63] [62] applied to [9].
[64] [52] applied to [63].
[65] [64] applied to [32].
[66] the constant Decidable.byContradiction.
[67] [66] applied to [12].
[68] the constant Nat.decLt.
[69] [68] applied to [11].
[70] [69] applied to [9].
[71] [67] applied to [70].
[72] the constant Not.
[73] [72] applied to [12].
[74] the constant let_have._proof_1_1.
[75] the variable bound 2 binders out (0 = nearest).
[76] [74] applied to [75].
[77] [76] applied to [9].
[78] the function of one explicit argument "a._@._internal.0.Features.2283316328._hygCtx._hyg.72" of type [73], returning [77].
[79] [71] applied to [78].
[80] the constant Exists.intro at universe levels (1).
[81] [80] applied to [1].
[82] the variable bound 3 binders out (0 = nearest).
[83] [10] applied to [82].
[84] [4] applied to [83].
[85] [84] applied to [39].
[86] the function of one explicit argument "m" of type [1], returning [85].
[87] [81] applied to [86].
[88] [87] applied to [11].
[89] the constant And.intro.
[90] [8] applied to [11].
[91] [90] applied to [75].
[92] [89] applied to [91].
[93] [24] applied to [11].
[94] [93] applied to [32].
[95] [15] applied to [94].
[96] [95] applied to [38].
[97] [92] applied to [96].
[98] [97] applied to [9].
[99] [66] applied to [96].
[100] the constant instDecidableEqNat.
[101] [100] applied to [94].
[102] [101] applied to [38].
[103] [99] applied to [102].
[104] [72] applied to [96].
[105] the constant let_have._proof_1_2.
[106] [105] applied to [82].
[107] [106] applied to [9].
[108] the function of one explicit argument "a._@._internal.0.Features.2283316328._hygCtx._hyg.84" of type [104], returning [107].
[109] [103] applied to [108].
[110] [98] applied to [109].
[111] [88] applied to [110].
[112] letting "h" of type [12] be [79], the term [111].
[113] letting "k" of type [1] be [65], the term [112].
[114] the function of one explicit argument "n" of type [1], returning [113].
The value (proof or definition) of let_have is [114].
```

## Declaration `instAddPt`

Axioms used: none.

```text
[1] the constant Add at universe levels (0).
[2] the constant Pt.
[3] [1] applied to [2].
The type (statement) of instAddPt is [3].
[4] the constant Add.mk at universe levels (0).
[5] [4] applied to [2].
[6] the constant Pt.add.
[7] [5] applied to [6].
The value (proof or definition) of instAddPt is [7].
```

## Declaration `Pt.add_comm`

Axioms used: propext.

```text
[1] the constant Pt.
[2] the constant Eq at universe levels (1).
[3] [2] applied to [1].
[4] the constant HAdd.hAdd at universe levels (0, 0, 0).
[5] [4] applied to [1].
[6] [5] applied to [1].
[7] [6] applied to [1].
[8] the constant instHAdd at universe levels (0).
[9] [8] applied to [1].
[10] the constant instAddPt.
[11] [9] applied to [10].
[12] [7] applied to [11].
[13] the variable bound 1 binders out (0 = nearest).
[14] [12] applied to [13].
[15] the variable bound 0 binders out (0 = nearest).
[16] [14] applied to [15].
[17] [3] applied to [16].
[18] [12] applied to [15].
[19] [18] applied to [13].
[20] [17] applied to [19].
[21] for every explicit argument "q" of type [1], the type [20].
[22] for every explicit argument "p" of type [1], the type [21].
The type (statement) of Pt.add_comm is [22].
[23] the constant id at universe levels (0).
[24] [23] applied to [20].
[25] the constant of_eq_true.
[26] the constant Pt.mk.
[27] the constant Int.
[28] [4] applied to [27].
[29] [28] applied to [27].
[30] [29] applied to [27].
[31] [8] applied to [27].
[32] the constant Int.instAdd.
[33] [31] applied to [32].
[34] [30] applied to [33].
[35] the constant Pt.x.
[36] [35] applied to [13].
[37] [34] applied to [36].
[38] [35] applied to [15].
[39] [37] applied to [38].
[40] [26] applied to [39].
[41] the constant Pt.y.
[42] [41] applied to [13].
[43] [34] applied to [42].
[44] [41] applied to [15].
[45] [43] applied to [44].
[46] [40] applied to [45].
[47] [3] applied to [46].
[48] the constant Pt.add.
[49] [48] applied to [15].
[50] [49] applied to [13].
[51] [47] applied to [50].
[52] [25] applied to [51].
[53] the constant Eq.trans at universe levels (1).
[54] the universe Sort 0.
[55] [53] applied to [54].
[56] [55] applied to [51].
[57] [47] applied to [46].
[58] [56] applied to [57].
[59] the constant True.
[60] [58] applied to [59].
[61] the constant congrArg at universe levels (1, 1).
[62] [61] applied to [1].
[63] [62] applied to [54].
[64] [63] applied to [50].
[65] [64] applied to [46].
[66] [65] applied to [47].
[67] the constant congr at universe levels (1, 1).
[68] [67] applied to [27].
[69] [68] applied to [1].
[70] [34] applied to [38].
[71] [70] applied to [36].
[72] [26] applied to [71].
[73] [69] applied to [72].
[74] [73] applied to [40].
[75] [34] applied to [44].
[76] [75] applied to [42].
[77] [74] applied to [76].
[78] [77] applied to [45].
[79] [61] applied to [27].
[80] for every explicit argument "y" of type [27], the type [1].
[81] [79] applied to [80].
[82] [81] applied to [71].
[83] [82] applied to [39].
[84] [83] applied to [26].
[85] the constant Int.add_comm.
[86] [85] applied to [38].
[87] [86] applied to [36].
[88] [84] applied to [87].
[89] [78] applied to [88].
[90] [85] applied to [44].
[91] [90] applied to [42].
[92] [89] applied to [91].
[93] [66] applied to [92].
[94] [60] applied to [93].
[95] the constant eq_self at universe levels (1).
[96] [95] applied to [1].
[97] [96] applied to [46].
[98] [94] applied to [97].
[99] [52] applied to [98].
[100] [24] applied to [99].
[101] the function of one explicit argument "q" of type [1], returning [100].
[102] the function of one explicit argument "p" of type [1], returning [101].
The value (proof or definition) of Pt.add_comm is [102].
```

## Declaration `isOdd`

Axioms used: none.

```text
[1] the constant Nat.
[2] the constant Bool.
[3] for every explicit argument "x._@.Init.Prelude.1907163184._hygCtx._hyg.10" of type [1], the type [2].
The type (statement) of isOdd is [3].
[4] the constant Nat.brecOn at universe levels (1).
[5] the constant PProd at universe levels (1, 1).
[6] [5] applied to [2].
[7] [6] applied to [2].
[8] the function of one explicit argument "t" of type [1], returning [7].
[9] [4] applied to [8].
[10] the variable bound 0 binders out (0 = nearest).
[11] [9] applied to [10].
[12] the constant Nat.below at universe levels (1).
[13] [12] applied to [8].
[14] [13] applied to [10].
[15] the constant PProd.mk at universe levels (1, 1).
[16] [15] applied to [2].
[17] [16] applied to [2].
[18] the constant isEven._f.
[19] the variable bound 1 binders out (0 = nearest).
[20] [18] applied to [19].
[21] [20] applied to [10].
[22] [17] applied to [21].
[23] the constant isOdd._f.
[24] [23] applied to [19].
[25] [24] applied to [10].
[26] [22] applied to [25].
[27] the function of one explicit argument "f" of type [14], returning [26].
[28] the function of one explicit argument "t" of type [1], returning [27].
[29] [11] applied to [28].
[30] field number 1 (counting from 0) of the PProd structure [29].
[31] the function of one explicit argument "x._@.Features.1926160020._hygCtx._hyg.35" of type [1], returning [30].
The value (proof or definition) of isOdd is [31].
```

## Declaration `ack`

Axioms used: Quot.sound, propext.

```text
[1] the constant Nat.
[2] for every explicit argument "n" of type [1], the type [1].
[3] for every explicit argument "a._@._internal._hyg.0" of type [1], the type [2].
The type (statement) of ack is [3].
[4] the constant ack._unary.
[5] the constant PSigma.mk at universe levels (1, 1).
[6] [5] applied to [1].
[7] the function of one explicit argument "x._@.Init.Prelude.427477602._hygCtx._hyg.10" of type [1], returning [1].
[8] [6] applied to [7].
[9] the variable bound 1 binders out (0 = nearest).
[10] [8] applied to [9].
[11] the variable bound 0 binders out (0 = nearest).
[12] [10] applied to [11].
[13] [4] applied to [12].
[14] the function of one explicit argument "a._@._internal._hyg.0" of type [1], returning [13].
[15] the function of one explicit argument "a._@._internal._hyg.0" of type [1], returning [14].
The value (proof or definition) of ack is [15].
```

## Declaration `exists_unique_like`

Axioms used: Quot.sound, propext.

```text
[1] the constant Exists at universe levels (1).
[2] the constant Nat.
[3] [1] applied to [2].
[4] the constant And.
[5] the constant Eq at universe levels (1).
[6] [5] applied to [2].
[7] the constant HAdd.hAdd at universe levels (0, 0, 0).
[8] [7] applied to [2].
[9] [8] applied to [2].
[10] [9] applied to [2].
[11] the constant instHAdd at universe levels (0).
[12] [11] applied to [2].
[13] the constant instAddNat.
[14] [12] applied to [13].
[15] [10] applied to [14].
[16] the variable bound 0 binders out (0 = nearest).
[17] [15] applied to [16].
[18] the constant OfNat.ofNat at universe levels (0).
[19] [18] applied to [2].
[20] the natural number literal 3.
[21] [19] applied to [20].
[22] the constant instOfNatNat.
[23] [22] applied to [20].
[24] [21] applied to [23].
[25] [17] applied to [24].
[26] [6] applied to [25].
[27] the natural number literal 5.
[28] [19] applied to [27].
[29] [22] applied to [27].
[30] [28] applied to [29].
[31] [26] applied to [30].
[32] [4] applied to [31].
[33] the variable bound 1 binders out (0 = nearest).
[34] [6] applied to [33].
[35] the variable bound 2 binders out (0 = nearest).
[36] [34] applied to [35].
[37] for every explicit argument "a._@._internal._hyg.0" of type [31], the type [36].
[38] for every explicit argument "y" of type [2], the type [37].
[39] [32] applied to [38].
[40] the function of one explicit argument "x" of type [2], returning [39].
[41] [3] applied to [40].
The type (statement) of exists_unique_like is [41].
[42] the constant Exists.intro at universe levels (1).
[43] [42] applied to [2].
[44] [43] applied to [40].
[45] the natural number literal 2.
[46] [19] applied to [45].
[47] [22] applied to [45].
[48] [46] applied to [47].
[49] [44] applied to [48].
[50] the constant And.intro.
[51] [15] applied to [48].
[52] [51] applied to [24].
[53] [6] applied to [52].
[54] [53] applied to [30].
[55] [50] applied to [54].
[56] [34] applied to [48].
[57] for every explicit argument "a._@._internal._hyg.0" of type [31], the type [56].
[58] for every explicit argument "y" of type [2], the type [57].
[59] [55] applied to [58].
[60] the constant rfl at universe levels (1).
[61] [60] applied to [2].
[62] [61] applied to [52].
[63] [59] applied to [62].
[64] the constant Decidable.byContradiction.
[65] [64] applied to [56].
[66] the constant instDecidableEqNat.
[67] [66] applied to [33].
[68] [67] applied to [48].
[69] [65] applied to [68].
[70] the constant Not.
[71] [70] applied to [56].
[72] the constant exists_unique_like._proof_1_1.
[73] [72] applied to [35].
[74] [73] applied to [33].
[75] [74] applied to [16].
[76] the function of one explicit argument "a._@._internal.0.Features.2020125379._hygCtx._hyg.50" of type [71], returning [75].
[77] [69] applied to [76].
[78] the function of one explicit argument "h" of type [31], returning [77].
[79] the function of one explicit argument "y" of type [2], returning [78].
[80] [63] applied to [79].
[81] [49] applied to [80].
The value (proof or definition) of exists_unique_like is [81].
```

## Declaration `Rose`

Axioms used: none.

Universe parameters: u.

```text
[1] the universe Sort (u+1).
[2] for every explicit argument "α" of type [1], the type [1].
The type (statement) of Rose is [2].
```

## Declaration `A.f`

Axioms used: none.

```text
[1] the constant Nat.
[2] for every explicit argument "n" of type [1], the type [1].
The type (statement) of A.f is [2].
[3] the constant HAdd.hAdd at universe levels (0, 0, 0).
[4] [3] applied to [1].
[5] [4] applied to [1].
[6] [5] applied to [1].
[7] the constant instHAdd at universe levels (0).
[8] [7] applied to [1].
[9] the constant instAddNat.
[10] [8] applied to [9].
[11] [6] applied to [10].
[12] the variable bound 0 binders out (0 = nearest).
[13] [11] applied to [12].
[14] the constant OfNat.ofNat at universe levels (0).
[15] [14] applied to [1].
[16] the natural number literal 1.
[17] [15] applied to [16].
[18] the constant instOfNatNat.
[19] [18] applied to [16].
[20] [17] applied to [19].
[21] [13] applied to [20].
[22] the function of one explicit argument "n" of type [1], returning [21].
The value (proof or definition) of A.f is [22].
```

## Declaration `two_fs`

Axioms used: none.

```text
[1] the constant Nat.
[2] the constant Eq at universe levels (1).
[3] [2] applied to [1].
[4] the constant A.f.
[5] the variable bound 0 binders out (0 = nearest).
[6] [4] applied to [5].
[7] [4] applied to [6].
[8] [3] applied to [7].
[9] the constant B.f.
[10] [9] applied to [5].
[11] [8] applied to [10].
[12] for every explicit argument "n" of type [1], the type [11].
The type (statement) of two_fs is [12].
[13] the constant rfl at universe levels (1).
[14] [13] applied to [1].
[15] [14] applied to [7].
[16] the function of one explicit argument "n" of type [1], returning [15].
The value (proof or definition) of two_fs is [16].
```

## Declaration `chars`

Axioms used: none.

```text
[1] the constant Ne at universe levels (1).
[2] the constant String.
[3] [1] applied to [2].
[4] the string literal "a\nb_{c}#\\ 漢".
[5] [3] applied to [4].
[6] the string literal "".
[7] [5] applied to [6].
The type (statement) of chars is [7].
[8] the constant of_decide_eq_true.
[9] [8] applied to [7].
[10] the constant instDecidableNot.
[11] the constant Eq at universe levels (1).
[12] [11] applied to [2].
[13] [12] applied to [4].
[14] [13] applied to [6].
[15] [10] applied to [14].
[16] the constant instDecidableEqString.
[17] [16] applied to [4].
[18] [17] applied to [6].
[19] [15] applied to [18].
[20] [9] applied to [19].
[21] the constant id at universe levels (0).
[22] the constant Bool.
[23] [11] applied to [22].
[24] the constant Decidable.decide.
[25] [24] applied to [7].
[26] [25] applied to [19].
[27] [23] applied to [26].
[28] the constant Bool.true.
[29] [27] applied to [28].
[30] [21] applied to [29].
[31] the constant Eq.refl at universe levels (1).
[32] [31] applied to [22].
[33] [32] applied to [28].
[34] [30] applied to [33].
[35] [20] applied to [34].
The value (proof or definition) of chars is [35].
```

## Declaration `Rose.size`

Axioms used: Quot.sound, propext.

Universe parameters: u.

```text
[1] the universe Sort (u+1).
[2] the constant Rose at universe levels (u).
[3] the variable bound 0 binders out (0 = nearest).
[4] [2] applied to [3].
[5] the constant Nat.
[6] for every explicit argument "a._@._internal._hyg.0" of type [4], the type [5].
[7] for every implicit argument "α" of type [1], the type [6].
The type (statement) of Rose.size is [7].
[8] the constant WellFounded.fix at universe levels ((u+1), 1).
[9] [8] applied to [4].
[10] the function of one explicit argument "a._@._internal._hyg.0" of type [4], returning [5].
[11] [9] applied to [10].
[12] the constant invImage at universe levels ((u+1), (u+1)).
[13] [12] applied to [4].
[14] [13] applied to [4].
[15] the function of one explicit argument "x._@.Features.1687928787._hygCtx._hyg.45" of type [4], returning [3].
[16] [14] applied to [15].
[17] the constant sizeOfWFRel at universe levels ((u+1)).
[18] [17] applied to [4].
[19] the constant Rose._sizeOf_inst at universe levels (u).
[20] [19] applied to [3].
[21] the constant instSizeOfDefault at universe levels ((u+1)).
[22] [21] applied to [3].
[23] [20] applied to [22].
[24] [18] applied to [23].
[25] [16] applied to [24].
[26] field number 0 (counting from 0) of the WellFoundedRelation structure [25].
[27] [11] applied to [26].
[28] the constant Rose.size._proof_1 at universe levels (u).
[29] [28] applied to [3].
[30] [27] applied to [29].
[31] the variable bound 1 binders out (0 = nearest).
[32] [2] applied to [31].
[33] the variable bound 2 binders out (0 = nearest).
[34] [2] applied to [33].
[35] [12] applied to [34].
[36] [35] applied to [34].
[37] the function of one explicit argument "x._@.Features.1687928787._hygCtx._hyg.45" of type [34], returning [3].
[38] [36] applied to [37].
[39] [17] applied to [34].
[40] [19] applied to [33].
[41] [21] applied to [33].
[42] [40] applied to [41].
[43] [39] applied to [42].
[44] [38] applied to [43].
[45] field number 0 (counting from 0) of the WellFoundedRelation structure [44].
[46] [45] applied to [3].
[47] [46] applied to [31].
[48] for every explicit argument "a._@._internal._hyg.0" of type [47], the type [5].
[49] for every explicit argument "y" of type [32], the type [48].
[50] the constant Rose.size.match_1 at universe levels (u, (u+1)).
[51] [50] applied to [33].
[52] the variable bound 3 binders out (0 = nearest).
[53] [2] applied to [52].
[54] the variable bound 4 binders out (0 = nearest).
[55] [2] applied to [54].
[56] [12] applied to [55].
[57] [56] applied to [55].
[58] the function of one explicit argument "x._@.Features.1687928787._hygCtx._hyg.45" of type [55], returning [3].
[59] [57] applied to [58].
[60] [17] applied to [55].
[61] [19] applied to [54].
[62] [21] applied to [54].
[63] [61] applied to [62].
[64] [60] applied to [63].
[65] [59] applied to [64].
[66] field number 0 (counting from 0) of the WellFoundedRelation structure [65].
[67] [66] applied to [3].
[68] [67] applied to [31].
[69] for every explicit argument "a._@._internal._hyg.0" of type [68], the type [5].
[70] for every explicit argument "y" of type [53], the type [69].
[71] for every explicit argument "x._@.Features.1687928787._hygCtx._hyg.46" of type [70], the type [5].
[72] the function of one explicit argument "x._@.Features.1687928787._hygCtx.7.Features.1687928787._hygCtx._hyg.18" of type [34], returning [71].
[73] [51] applied to [72].
[74] [73] applied to [31].
[75] the constant List at universe levels (u).
[76] [75] applied to [53].
[77] the variable bound 5 binders out (0 = nearest).
[78] [2] applied to [77].
[79] [12] applied to [78].
[80] [79] applied to [78].
[81] the function of one explicit argument "x._@.Features.1687928787._hygCtx._hyg.45" of type [78], returning [3].
[82] [80] applied to [81].
[83] [17] applied to [78].
[84] [19] applied to [77].
[85] [21] applied to [77].
[86] [84] applied to [85].
[87] [83] applied to [86].
[88] [82] applied to [87].
[89] field number 0 (counting from 0) of the WellFoundedRelation structure [88].
[90] [89] applied to [3].
[91] the constant Rose.node at universe levels (u).
[92] [91] applied to [77].
[93] [92] applied to [33].
[94] [93] applied to [31].
[95] [90] applied to [94].
[96] for every explicit argument "a._@._internal._hyg.0" of type [95], the type [5].
[97] for every explicit argument "y" of type [55], the type [96].
[98] the constant HAdd.hAdd at universe levels (0, 0, 0).
[99] [98] applied to [5].
[100] [99] applied to [5].
[101] [100] applied to [5].
[102] the constant instHAdd at universe levels (0).
[103] [102] applied to [5].
[104] the constant instAddNat.
[105] [103] applied to [104].
[106] [101] applied to [105].
[107] the constant OfNat.ofNat at universe levels (0).
[108] [107] applied to [5].
[109] the natural number literal 1.
[110] [108] applied to [109].
[111] the constant instOfNatNat.
[112] [111] applied to [109].
[113] [110] applied to [112].
[114] [106] applied to [113].
[115] the constant List.sum at universe levels (0).
[116] [115] applied to [5].
[117] [116] applied to [104].
[118] the constant Zero.ofOfNat0 at universe levels (0).
[119] [118] applied to [5].
[120] the natural number literal 0.
[121] [111] applied to [120].
[122] [119] applied to [121].
[123] [117] applied to [122].
[124] the constant List.map at universe levels (u, 0).
[125] the constant Subtype at universe levels ((u+1)).
[126] [125] applied to [78].
[127] the constant Membership.mem at universe levels (u, u).
[128] the variable bound 6 binders out (0 = nearest).
[129] [2] applied to [128].
[130] [127] applied to [129].
[131] [75] applied to [129].
[132] [130] applied to [131].
[133] the constant List.instMembership at universe levels (u).
[134] [133] applied to [129].
[135] [132] applied to [134].
[136] [135] applied to [33].
[137] [136] applied to [3].
[138] the function of one explicit argument "x" of type [78], returning [137].
[139] [126] applied to [138].
[140] [124] applied to [139].
[141] [140] applied to [5].
[142] the constant Subtype.val at universe levels ((u+1)).
[143] [142] applied to [129].
[144] the variable bound 7 binders out (0 = nearest).
[145] [2] applied to [144].
[146] [127] applied to [145].
[147] [75] applied to [145].
[148] [146] applied to [147].
[149] [133] applied to [145].
[150] [148] applied to [149].
[151] [150] applied to [52].
[152] [151] applied to [3].
[153] the function of one explicit argument "x" of type [129], returning [152].
[154] [143] applied to [153].
[155] [154] applied to [3].
[156] [31] applied to [155].
[157] the constant Rose.size._proof_2 at universe levels (u).
[158] [157] applied to [128].
[159] [158] applied to [52].
[160] [159] applied to [33].
[161] [160] applied to [3].
[162] [156] applied to [161].
[163] the function of one explicit argument "c" of type [139], returning [162].
[164] [141] applied to [163].
[165] the constant List.attach at universe levels (u).
[166] [165] applied to [78].
[167] [166] applied to [31].
[168] [164] applied to [167].
[169] [123] applied to [168].
[170] [114] applied to [169].
[171] the function of one explicit argument "x._@.Features.1687928787._hygCtx._hyg.46" of type [97], returning [170].
[172] the function of one explicit argument "cs" of type [76], returning [171].
[173] the function of one explicit argument "a._@._internal.0.Features.1687928787._hygCtx._hyg.26" of type [33], returning [172].
[174] [74] applied to [173].
[175] [174] applied to [3].
[176] the function of one explicit argument "a._@._internal._hyg.0" of type [49], returning [175].
[177] the function of one explicit argument "a._@._internal._hyg.0" of type [4], returning [176].
[178] [30] applied to [177].
[179] the function of one implicit argument "α" of type [1], returning [178].
The value (proof or definition) of Rose.size is [179].
```

## Declaration `«my fun»`

Axioms used: none.

```text
[1] the constant Nat.
[2] for every explicit argument "n" of type [1], the type [1].
The type (statement) of «my fun» is [2].
[3] the constant HAdd.hAdd at universe levels (0, 0, 0).
[4] [3] applied to [1].
[5] [4] applied to [1].
[6] [5] applied to [1].
[7] the constant instHAdd at universe levels (0).
[8] [7] applied to [1].
[9] the constant instAddNat.
[10] [8] applied to [9].
[11] [6] applied to [10].
[12] the variable bound 0 binders out (0 = nearest).
[13] [11] applied to [12].
[14] the constant OfNat.ofNat at universe levels (0).
[15] [14] applied to [1].
[16] the natural number literal 1.
[17] [15] applied to [16].
[18] the constant instOfNatNat.
[19] [18] applied to [16].
[20] [17] applied to [19].
[21] [13] applied to [20].
[22] the function of one explicit argument "n" of type [1], returning [21].
The value (proof or definition) of «my fun» is [22].
```

## Declaration `calc_use`

Axioms used: none.

```text
[1] the constant Nat.
[2] the constant LE.le at universe levels (0).
[3] [2] applied to [1].
[4] the constant instLENat.
[5] [3] applied to [4].
[6] the variable bound 2 binders out (0 = nearest).
[7] [5] applied to [6].
[8] the variable bound 1 binders out (0 = nearest).
[9] [7] applied to [8].
[10] the constant LT.lt at universe levels (0).
[11] [10] applied to [1].
[12] the constant instLTNat.
[13] [11] applied to [12].
[14] [13] applied to [6].
[15] [14] applied to [8].
[16] the variable bound 4 binders out (0 = nearest).
[17] [13] applied to [16].
[18] the constant HAdd.hAdd at universe levels (0, 0, 0).
[19] [18] applied to [1].
[20] [19] applied to [1].
[21] [20] applied to [1].
[22] the constant instHAdd at universe levels (0).
[23] [22] applied to [1].
[24] the constant instAddNat.
[25] [23] applied to [24].
[26] [21] applied to [25].
[27] [26] applied to [6].
[28] the constant OfNat.ofNat at universe levels (0).
[29] [28] applied to [1].
[30] the natural number literal 1.
[31] [29] applied to [30].
[32] the constant instOfNatNat.
[33] [32] applied to [30].
[34] [31] applied to [33].
[35] [27] applied to [34].
[36] [17] applied to [35].
[37] for every explicit argument "h2" of type [15], the type [36].
[38] for every explicit argument "h1" of type [9], the type [37].
[39] for every explicit argument "c" of type [1], the type [38].
[40] for every explicit argument "b" of type [1], the type [39].
[41] for every explicit argument "a" of type [1], the type [40].
The type (statement) of calc_use is [41].
[42] the constant Trans.trans at universe levels (0, 0, 0, 1, 1, 1).
[43] [42] applied to [1].
[44] [43] applied to [1].
[45] [44] applied to [1].
[46] [45] applied to [13].
[47] [46] applied to [13].
[48] [13] applied to [8].
[49] the variable bound 0 binders out (0 = nearest).
[50] [48] applied to [49].
[51] the function of one explicit argument "x2._@.Init.WF.1007480251._hygCtx._hyg.20" of type [1], returning [50].
[52] the function of one explicit argument "x1._@.Init.WF.1007480251._hygCtx._hyg.20" of type [1], returning [51].
[53] [47] applied to [52].
[54] the constant Nat.instTransLt.
[55] [53] applied to [54].
[56] [55] applied to [16].
[57] [56] applied to [6].
[58] [57] applied to [35].
[59] [45] applied to [5].
[60] [59] applied to [13].
[61] [60] applied to [52].
[62] the constant Nat.instTransLeLt.
[63] [61] applied to [62].
[64] [63] applied to [16].
[65] the variable bound 3 binders out (0 = nearest).
[66] [64] applied to [65].
[67] [66] applied to [6].
[68] [67] applied to [8].
[69] [68] applied to [49].
[70] [58] applied to [69].
[71] the constant Nat.lt_succ_self.
[72] [71] applied to [6].
[73] [70] applied to [72].
[74] the function of one explicit argument "h2" of type [15], returning [73].
[75] the function of one explicit argument "h1" of type [9], returning [74].
[76] the function of one explicit argument "c" of type [1], returning [75].
[77] the function of one explicit argument "b" of type [1], returning [76].
[78] the function of one explicit argument "a" of type [1], returning [77].
The value (proof or definition) of calc_use is [78].
```

## Declaration `gcd'`

Axioms used: none.

```text
[1] the constant Nat.
[2] for every explicit argument "n" of type [1], the type [1].
[3] for every explicit argument "a._@._internal._hyg.0" of type [1], the type [2].
The type (statement) of gcd' is [3].
[4] the constant gcd'._unary.
[5] the constant PSigma.mk at universe levels (1, 1).
[6] [5] applied to [1].
[7] the function of one explicit argument "x._@.Init.Prelude.427477602._hygCtx._hyg.10" of type [1], returning [1].
[8] [6] applied to [7].
[9] the variable bound 1 binders out (0 = nearest).
[10] [8] applied to [9].
[11] the variable bound 0 binders out (0 = nearest).
[12] [10] applied to [11].
[13] [4] applied to [12].
[14] the function of one explicit argument "b" of type [1], returning [13].
[15] the function of one explicit argument "a" of type [1], returning [14].
The value (proof or definition) of gcd' is [15].
```

## Declaration `heq_thing`

Axioms used: none.

```text
[1] the constant Nat.
[2] the constant Eq at universe levels (1).
[3] [2] applied to [1].
[4] the variable bound 1 binders out (0 = nearest).
[5] [3] applied to [4].
[6] the variable bound 0 binders out (0 = nearest).
[7] [5] applied to [6].
[8] the constant Fin.
[9] the variable bound 2 binders out (0 = nearest).
[10] [8] applied to [9].
[11] the constant HEq at universe levels (1).
[12] the variable bound 3 binders out (0 = nearest).
[13] [8] applied to [12].
[14] [11] applied to [13].
[15] [14] applied to [6].
[16] [15] applied to [10].
[17] the constant Eq.rec at universe levels (1, 1).
[18] [17] applied to [1].
[19] [18] applied to [12].
[20] the variable bound 4 binders out (0 = nearest).
[21] [3] applied to [20].
[22] [21] applied to [6].
[23] [8] applied to [4].
[24] the function of one explicit argument "h._@.Features.2730641156._hygCtx._hyg.21" of type [22], returning [23].
[25] the function of one explicit argument "x._@.Features.2730641156._hygCtx._hyg.20" of type [1], returning [24].
[26] [19] applied to [25].
[27] [26] applied to [6].
[28] [27] applied to [9].
[29] [28] applied to [4].
[30] [16] applied to [29].
[31] for every explicit argument "x" of type [10], the type [30].
[32] for every explicit argument "h" of type [7], the type [31].
[33] for every implicit argument "m" of type [1], the type [32].
[34] for every implicit argument "n" of type [1], the type [33].
The type (statement) of heq_thing is [34].
[35] the constant Eq.rec at universe levels (0, 1).
[36] [35] applied to [1].
[37] [36] applied to [12].
[38] the variable bound 5 binders out (0 = nearest).
[39] [8] applied to [38].
[40] [11] applied to [39].
[41] [40] applied to [9].
[42] [41] applied to [23].
[43] [18] applied to [38].
[44] the variable bound 6 binders out (0 = nearest).
[45] [3] applied to [44].
[46] [45] applied to [6].
[47] the function of one explicit argument "h._@.Features.2730641156._hygCtx._hyg.21" of type [46], returning [23].
[48] the function of one explicit argument "x._@.Features.2730641156._hygCtx._hyg.20" of type [1], returning [47].
[49] [43] applied to [48].
[50] [49] applied to [9].
[51] [50] applied to [4].
[52] [51] applied to [6].
[53] [42] applied to [52].
[54] the function of one explicit argument "h" of type [22], returning [53].
[55] the function of one implicit argument "m" of type [1], returning [54].
[56] [37] applied to [55].
[57] the constant HEq.rfl at universe levels (1).
[58] [57] applied to [13].
[59] [58] applied to [6].
[60] [56] applied to [59].
[61] [60] applied to [9].
[62] [61] applied to [4].
[63] the function of one explicit argument "x" of type [10], returning [62].
[64] the function of one explicit argument "h" of type [7], returning [63].
[65] the function of one implicit argument "m" of type [1], returning [64].
[66] the function of one implicit argument "n" of type [1], returning [65].
The value (proof or definition) of heq_thing is [66].
```

## Declaration `uses_sorry`

**WARNING: NOT PROVED.** This depends on `sorry`.

Axioms used: sorryAx.

```text
[1] the constant Nat.
[2] the constant LT.lt at universe levels (0).
[3] [2] applied to [1].
[4] the constant instLTNat.
[5] [3] applied to [4].
[6] the variable bound 0 binders out (0 = nearest).
[7] [5] applied to [6].
[8] [7] applied to [6].
[9] for every explicit argument "n" of type [1], the type [8].
The type (statement) of uses_sorry is [9].
[10] the constant sorryAx at universe levels (0).
[11] the constant Lean.Name.
[12] the variable bound 1 binders out (0 = nearest).
[13] [5] applied to [12].
[14] [13] applied to [12].
[15] for every explicit argument "tag" of type [11], the type [14].
[16] [10] applied to [15].
[17] the constant Bool.false.
[18] [16] applied to [17].
[19] the constant Lean.Name.num.
[20] the constant Lean.Name.str.
[21] the constant Lean.Name.anonymous.
[22] [20] applied to [21].
[23] the string literal "Features".
[24] [22] applied to [23].
[25] [19] applied to [24].
[26] the constant OfNat.ofNat at universe levels (0).
[27] [26] applied to [1].
[28] the natural number literal 10.
[29] [27] applied to [28].
[30] the constant instOfNatNat.
[31] [30] applied to [28].
[32] [29] applied to [31].
[33] [25] applied to [32].
[34] [19] applied to [33].
[35] the natural number literal 40.
[36] [27] applied to [35].
[37] [30] applied to [35].
[38] [36] applied to [37].
[39] [34] applied to [38].
[40] [19] applied to [39].
[41] [40] applied to [32].
[42] [19] applied to [41].
[43] the natural number literal 45.
[44] [27] applied to [43].
[45] [30] applied to [43].
[46] [44] applied to [45].
[47] [42] applied to [46].
[48] [19] applied to [47].
[49] [48] applied to [38].
[50] [19] applied to [49].
[51] [50] applied to [46].
[52] [20] applied to [51].
[53] the string literal "_sorry".
[54] [52] applied to [53].
[55] [20] applied to [54].
[56] the string literal "_@".
[57] [55] applied to [56].
[58] [20] applied to [57].
[59] [58] applied to [23].
[60] [19] applied to [59].
[61] the natural number literal 117748877.
[62] [27] applied to [61].
[63] [30] applied to [61].
[64] [62] applied to [63].
[65] [60] applied to [64].
[66] [20] applied to [65].
[67] the string literal "_hygCtx".
[68] [66] applied to [67].
[69] [20] applied to [68].
[70] the string literal "_hyg".
[71] [69] applied to [70].
[72] [19] applied to [71].
[73] the natural number literal 9.
[74] [27] applied to [73].
[75] [30] applied to [73].
[76] [74] applied to [75].
[77] [72] applied to [76].
[78] [18] applied to [77].
[79] the function of one explicit argument "n" of type [1], returning [78].
The value (proof or definition) of uses_sorry is [79].
```

## Declaration `big_number`

Axioms used: none.

```text
[1] the constant GT.gt at universe levels (0).
[2] the constant Nat.
[3] [1] applied to [2].
[4] the constant instLTNat.
[5] [3] applied to [4].
[6] the constant OfNat.ofNat at universe levels (0).
[7] [6] applied to [2].
[8] the natural number literal 123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890.
[9] [7] applied to [8].
[10] the constant instOfNatNat.
[11] [10] applied to [8].
[12] [9] applied to [11].
[13] [5] applied to [12].
[14] the natural number literal 0.
[15] [7] applied to [14].
[16] [10] applied to [14].
[17] [15] applied to [16].
[18] [13] applied to [17].
The type (statement) of big_number is [18].
[19] the constant of_decide_eq_true.
[20] [19] applied to [18].
[21] the constant Nat.decLt.
[22] [21] applied to [17].
[23] [22] applied to [12].
[24] [20] applied to [23].
[25] the constant id at universe levels (0).
[26] the constant Eq at universe levels (1).
[27] the constant Bool.
[28] [26] applied to [27].
[29] the constant Decidable.decide.
[30] [29] applied to [18].
[31] [30] applied to [23].
[32] [28] applied to [31].
[33] the constant Bool.true.
[34] [32] applied to [33].
[35] [25] applied to [34].
[36] the constant Eq.refl at universe levels (1).
[37] [36] applied to [27].
[38] [37] applied to [33].
[39] [35] applied to [38].
[40] [24] applied to [39].
The value (proof or definition) of big_number is [40].
```

## Declaration `fin_thing`

Axioms used: none.

```text
[1] the constant Fin.
[2] the constant OfNat.ofNat at universe levels (0).
[3] the constant Nat.
[4] [2] applied to [3].
[5] the natural number literal 3.
[6] [4] applied to [5].
[7] the constant instOfNatNat.
[8] [7] applied to [5].
[9] [6] applied to [8].
[10] [1] applied to [9].
[11] the constant LT.lt at universe levels (0).
[12] [11] applied to [3].
[13] the constant instLTNat.
[14] [12] applied to [13].
[15] the constant Fin.val.
[16] [15] applied to [9].
[17] the variable bound 0 binders out (0 = nearest).
[18] [16] applied to [17].
[19] [14] applied to [18].
[20] [19] applied to [9].
[21] for every explicit argument "i" of type [10], the type [20].
The type (statement) of fin_thing is [21].
[22] the constant Fin.isLt.
[23] [22] applied to [9].
[24] [23] applied to [17].
[25] the function of one explicit argument "i" of type [10], returning [24].
The value (proof or definition) of fin_thing is [25].
```

## Declaration `long_list`

Axioms used: none.

```text
[1] the constant Eq at universe levels (1).
[2] the constant Nat.
[3] [1] applied to [2].
[4] the constant List.length at universe levels (0).
[5] [4] applied to [2].
[6] the constant List.cons at universe levels (0).
[7] [6] applied to [2].
[8] the constant OfNat.ofNat at universe levels (0).
[9] [8] applied to [2].
[10] the natural number literal 1.
[11] [9] applied to [10].
[12] the constant instOfNatNat.
[13] [12] applied to [10].
[14] [11] applied to [13].
[15] [7] applied to [14].
[16] the natural number literal 2.
[17] [9] applied to [16].
[18] [12] applied to [16].
[19] [17] applied to [18].
[20] [7] applied to [19].
[21] the natural number literal 3.
[22] [9] applied to [21].
[23] [12] applied to [21].
[24] [22] applied to [23].
[25] [7] applied to [24].
[26] the natural number literal 4.
[27] [9] applied to [26].
[28] [12] applied to [26].
[29] [27] applied to [28].
[30] [7] applied to [29].
[31] the natural number literal 5.
[32] [9] applied to [31].
[33] [12] applied to [31].
[34] [32] applied to [33].
[35] [7] applied to [34].
[36] the natural number literal 6.
[37] [9] applied to [36].
[38] [12] applied to [36].
[39] [37] applied to [38].
[40] [7] applied to [39].
[41] the natural number literal 7.
[42] [9] applied to [41].
[43] [12] applied to [41].
[44] [42] applied to [43].
[45] [7] applied to [44].
[46] the natural number literal 8.
[47] [9] applied to [46].
[48] [12] applied to [46].
[49] [47] applied to [48].
[50] [7] applied to [49].
[51] the natural number literal 9.
[52] [9] applied to [51].
[53] [12] applied to [51].
[54] [52] applied to [53].
[55] [7] applied to [54].
[56] the natural number literal 10.
[57] [9] applied to [56].
[58] [12] applied to [56].
[59] [57] applied to [58].
[60] [7] applied to [59].
[61] the natural number literal 11.
[62] [9] applied to [61].
[63] [12] applied to [61].
[64] [62] applied to [63].
[65] [7] applied to [64].
[66] the natural number literal 12.
[67] [9] applied to [66].
[68] [12] applied to [66].
[69] [67] applied to [68].
[70] [7] applied to [69].
[71] the natural number literal 13.
[72] [9] applied to [71].
[73] [12] applied to [71].
[74] [72] applied to [73].
[75] [7] applied to [74].
[76] the natural number literal 14.
[77] [9] applied to [76].
[78] [12] applied to [76].
[79] [77] applied to [78].
[80] [7] applied to [79].
[81] the natural number literal 15.
[82] [9] applied to [81].
[83] [12] applied to [81].
[84] [82] applied to [83].
[85] [7] applied to [84].
[86] the natural number literal 16.
[87] [9] applied to [86].
[88] [12] applied to [86].
[89] [87] applied to [88].
[90] [7] applied to [89].
[91] the natural number literal 17.
[92] [9] applied to [91].
[93] [12] applied to [91].
[94] [92] applied to [93].
[95] [7] applied to [94].
[96] the natural number literal 18.
[97] [9] applied to [96].
[98] [12] applied to [96].
[99] [97] applied to [98].
[100] [7] applied to [99].
[101] the natural number literal 19.
[102] [9] applied to [101].
[103] [12] applied to [101].
[104] [102] applied to [103].
[105] [7] applied to [104].
[106] the natural number literal 20.
[107] [9] applied to [106].
[108] [12] applied to [106].
[109] [107] applied to [108].
[110] [7] applied to [109].
[111] the natural number literal 21.
[112] [9] applied to [111].
[113] [12] applied to [111].
[114] [112] applied to [113].
[115] [7] applied to [114].
[116] the natural number literal 22.
[117] [9] applied to [116].
[118] [12] applied to [116].
[119] [117] applied to [118].
[120] [7] applied to [119].
[121] the natural number literal 23.
[122] [9] applied to [121].
[123] [12] applied to [121].
[124] [122] applied to [123].
[125] [7] applied to [124].
[126] the natural number literal 24.
[127] [9] applied to [126].
[128] [12] applied to [126].
[129] [127] applied to [128].
[130] [7] applied to [129].
[131] the natural number literal 25.
[132] [9] applied to [131].
[133] [12] applied to [131].
[134] [132] applied to [133].
[135] [7] applied to [134].
[136] the natural number literal 26.
[137] [9] applied to [136].
[138] [12] applied to [136].
[139] [137] applied to [138].
[140] [7] applied to [139].
[141] the natural number literal 27.
[142] [9] applied to [141].
[143] [12] applied to [141].
[144] [142] applied to [143].
[145] [7] applied to [144].
[146] the natural number literal 28.
[147] [9] applied to [146].
[148] [12] applied to [146].
[149] [147] applied to [148].
[150] [7] applied to [149].
[151] the natural number literal 29.
[152] [9] applied to [151].
[153] [12] applied to [151].
[154] [152] applied to [153].
[155] [7] applied to [154].
[156] the natural number literal 30.
[157] [9] applied to [156].
[158] [12] applied to [156].
[159] [157] applied to [158].
[160] [7] applied to [159].
[161] the constant List.nil at universe levels (0).
[162] [161] applied to [2].
[163] [160] applied to [162].
[164] [155] applied to [163].
[165] [150] applied to [164].
[166] [145] applied to [165].
[167] [140] applied to [166].
[168] [135] applied to [167].
[169] [130] applied to [168].
[170] [125] applied to [169].
[171] [120] applied to [170].
[172] [115] applied to [171].
[173] [110] applied to [172].
[174] [105] applied to [173].
[175] [100] applied to [174].
[176] [95] applied to [175].
[177] [90] applied to [176].
[178] [85] applied to [177].
[179] [80] applied to [178].
[180] [75] applied to [179].
[181] [70] applied to [180].
[182] [65] applied to [181].
[183] [60] applied to [182].
[184] [55] applied to [183].
[185] [50] applied to [184].
[186] [45] applied to [185].
[187] [40] applied to [186].
[188] [35] applied to [187].
[189] [30] applied to [188].
[190] [25] applied to [189].
[191] [20] applied to [190].
[192] [15] applied to [191].
[193] [5] applied to [192].
[194] [3] applied to [193].
[195] [194] applied to [159].
The type (statement) of long_list is [195].
[196] the constant rfl at universe levels (1).
[197] [196] applied to [2].
[198] [197] applied to [193].
The value (proof or definition) of long_list is [198].
```

## Declaration `parity.match_1`

Axioms used: none.

Universe parameters: u_1.

```text
[1] the constant Nat.
[2] the universe Sort u_1.
[3] for every explicit argument "x._@.Init.Prelude.427477602._hygCtx.10.Init.Prelude.427477602._hygCtx._hyg.21" of type [1], the type [2].
[4] the constant Unit.
[5] the variable bound 2 binders out (0 = nearest).
[6] the constant OfNat.ofNat at universe levels (0).
[7] [6] applied to [1].
[8] the natural number literal 0.
[9] [7] applied to [8].
[10] the constant instOfNatNat.
[11] [10] applied to [8].
[12] [9] applied to [11].
[13] [5] applied to [12].
[14] for every explicit argument "_" of type [4], the type [13].
[15] the variable bound 3 binders out (0 = nearest).
[16] the variable bound 0 binders out (0 = nearest).
[17] [15] applied to [16].
[18] for every explicit argument "t" of type [1], the type [17].
[19] [15] applied to [5].
[20] for every explicit argument "h_2" of type [18], the type [19].
[21] for every explicit argument "h_1" of type [14], the type [20].
[22] for every explicit argument "x._@.Features.2325633142._hygCtx._hyg.15" of type [1], the type [21].
[23] for every explicit argument "motive" of type [3], the type [22].
The type (statement) of parity.match_1 is [23].
[24] the constant dite at universe levels (u_1).
[25] [24] applied to [19].
[26] the constant Eq at universe levels (1).
[27] [26] applied to [1].
[28] [27] applied to [5].
[29] [28] applied to [12].
[30] [25] applied to [29].
[31] the constant instDecidableEqNat.
[32] [31] applied to [5].
[33] [32] applied to [12].
[34] [30] applied to [33].
[35] the constant Eq.ndrec_symm at universe levels (u_1, 1).
[36] [35] applied to [1].
[37] [36] applied to [12].
[38] the variable bound 4 binders out (0 = nearest).
[39] [38] applied to [16].
[40] the function of one explicit argument "x" of type [1], returning [39].
[41] [37] applied to [40].
[42] the variable bound 1 binders out (0 = nearest).
[43] the constant Unit.unit.
[44] [42] applied to [43].
[45] [41] applied to [44].
[46] [45] applied to [5].
[47] [34] applied to [46].
[48] the constant Not.
[49] [48] applied to [29].
[50] [42] applied to [15].
[51] the function of one explicit argument "h_1" of type [49], returning [50].
[52] [47] applied to [51].
[53] the function of one explicit argument "h_2" of type [18], returning [52].
[54] the function of one explicit argument "h_1" of type [14], returning [53].
[55] the function of one explicit argument "x._@.Features.2325633142._hygCtx._hyg.15" of type [1], returning [54].
[56] the function of one explicit argument "motive" of type [3], returning [55].
The value (proof or definition) of parity.match_1 is [56].
```

## Declaration `Pt.mk`

Axioms used: none.

```text
[1] the constant Int.
[2] the constant Pt.
[3] for every explicit argument "y" of type [1], the type [2].
[4] for every explicit argument "x" of type [1], the type [3].
The type (statement) of Pt.mk is [4].
```

## Declaration `Vec.nil`

Axioms used: none.

```text
[1] the universe Sort 1.
[2] the constant Vec.
[3] the variable bound 0 binders out (0 = nearest).
[4] [2] applied to [3].
[5] the constant OfNat.ofNat at universe levels (0).
[6] the constant Nat.
[7] [5] applied to [6].
[8] the natural number literal 0.
[9] [7] applied to [8].
[10] the constant instOfNatNat.
[11] [10] applied to [8].
[12] [9] applied to [11].
[13] [4] applied to [12].
[14] for every implicit argument "α" of type [1], the type [13].
The type (statement) of Vec.nil is [14].
```

## Declaration `Vec.cons`

Axioms used: none.

```text
[1] the universe Sort 1.
[2] the variable bound 0 binders out (0 = nearest).
[3] the constant Nat.
[4] the constant Vec.
[5] the variable bound 2 binders out (0 = nearest).
[6] [4] applied to [5].
[7] [6] applied to [2].
[8] the variable bound 3 binders out (0 = nearest).
[9] [4] applied to [8].
[10] the constant HAdd.hAdd at universe levels (0, 0, 0).
[11] [10] applied to [3].
[12] [11] applied to [3].
[13] [12] applied to [3].
[14] the constant instHAdd at universe levels (0).
[15] [14] applied to [3].
[16] the constant instAddNat.
[17] [15] applied to [16].
[18] [13] applied to [17].
[19] the variable bound 1 binders out (0 = nearest).
[20] [18] applied to [19].
[21] the constant OfNat.ofNat at universe levels (0).
[22] [21] applied to [3].
[23] the natural number literal 1.
[24] [22] applied to [23].
[25] the constant instOfNatNat.
[26] [25] applied to [23].
[27] [24] applied to [26].
[28] [20] applied to [27].
[29] [9] applied to [28].
[30] for every explicit argument "a._@._internal._hyg.0" of type [7], the type [29].
[31] for every implicit argument "n" of type [3], the type [30].
[32] for every explicit argument "a._@._internal._hyg.0" of type [2], the type [31].
[33] for every implicit argument "α" of type [1], the type [32].
The type (statement) of Vec.cons is [33].
```

## Declaration `Vec.head.match_1`

Axioms used: propext.

Universe parameters: u_1.

```text
[1] the universe Sort 1.
[2] the constant Nat.
[3] the constant Vec.
[4] the variable bound 1 binders out (0 = nearest).
[5] [3] applied to [4].
[6] the constant HAdd.hAdd at universe levels (0, 0, 0).
[7] [6] applied to [2].
[8] [7] applied to [2].
[9] [8] applied to [2].
[10] the constant instHAdd at universe levels (0).
[11] [10] applied to [2].
[12] the constant instAddNat.
[13] [11] applied to [12].
[14] [9] applied to [13].
[15] the variable bound 0 binders out (0 = nearest).
[16] [14] applied to [15].
[17] the constant OfNat.ofNat at universe levels (0).
[18] [17] applied to [2].
[19] the natural number literal 1.
[20] [18] applied to [19].
[21] the constant instOfNatNat.
[22] [21] applied to [19].
[23] [20] applied to [22].
[24] [16] applied to [23].
[25] [5] applied to [24].
[26] the universe Sort u_1.
[27] for every explicit argument "x._@.Features.3139159517._hygCtx.15.Features.3139159517._hygCtx._hyg.26" of type [25], the type [26].
[28] the variable bound 2 binders out (0 = nearest).
[29] [3] applied to [28].
[30] [14] applied to [4].
[31] [30] applied to [23].
[32] [29] applied to [31].
[33] the variable bound 3 binders out (0 = nearest).
[34] the variable bound 4 binders out (0 = nearest).
[35] [3] applied to [34].
[36] [35] applied to [33].
[37] the constant Vec.cons.
[38] the variable bound 5 binders out (0 = nearest).
[39] [37] applied to [38].
[40] [39] applied to [4].
[41] [40] applied to [34].
[42] [41] applied to [15].
[43] [33] applied to [42].
[44] for every explicit argument "a._@._internal.0.Features.3139159517._hygCtx._hyg.34" of type [36], the type [43].
[45] for every explicit argument "a" of type [33], the type [44].
[46] [28] applied to [4].
[47] for every explicit argument "h_1" of type [45], the type [46].
[48] for every explicit argument "x._@.Features.3139159517._hygCtx.15.Features.3139159517._hygCtx._hyg.26" of type [32], the type [47].
[49] for every explicit argument "motive" of type [27], the type [48].
[50] for every implicit argument "n" of type [2], the type [49].
[51] for every implicit argument "α" of type [1], the type [50].
The type (statement) of Vec.head.match_1 is [51].
[52] the constant Vec.casesOn at universe levels (u_1).
[53] [52] applied to [34].
[54] [3] applied to [38].
[55] [54] applied to [15].
[56] the constant Eq at universe levels (1).
[57] [56] applied to [2].
[58] [14] applied to [38].
[59] [58] applied to [23].
[60] [57] applied to [59].
[61] [60] applied to [4].
[62] the constant HEq at universe levels (1).
[63] the variable bound 7 binders out (0 = nearest).
[64] [3] applied to [63].
[65] the variable bound 6 binders out (0 = nearest).
[66] [14] applied to [65].
[67] [66] applied to [23].
[68] [64] applied to [67].
[69] [62] applied to [68].
[70] [69] applied to [34].
[71] [64] applied to [28].
[72] [70] applied to [71].
[73] [72] applied to [4].
[74] [65] applied to [38].
[75] for every explicit argument "h" of type [73], the type [74].
[76] for every explicit argument "h" of type [61], the type [75].
[77] the function of one explicit argument "x" of type [55], returning [76].
[78] the function of one explicit argument "a._@._internal._hyg.0" of type [2], returning [77].
[79] [53] applied to [78].
[80] [14] applied to [33].
[81] [80] applied to [23].
[82] [79] applied to [81].
[83] [82] applied to [4].
[84] [57] applied to [81].
[85] the natural number literal 0.
[86] [18] applied to [85].
[87] [21] applied to [85].
[88] [86] applied to [87].
[89] [84] applied to [88].
[90] the constant False.elim at universe levels (u_1).
[91] [14] applied to [34].
[92] [91] applied to [23].
[93] [54] applied to [92].
[94] [62] applied to [93].
[95] [94] applied to [28].
[96] [54] applied to [88].
[97] [95] applied to [96].
[98] the constant Vec.nil.
[99] [98] applied to [38].
[100] [97] applied to [99].
[101] [34] applied to [33].
[102] for every explicit argument "h" of type [100], the type [101].
[103] [90] applied to [102].
[104] the constant noConfusion_of_Nat at universe levels (1).
[105] [104] applied to [2].
[106] the constant Nat.ctorIdx.
[107] [105] applied to [106].
[108] the constant Nat.succ.
[109] the constant Nat.add.
[110] [109] applied to [34].
[111] [110] applied to [85].
[112] [108] applied to [111].
[113] [107] applied to [112].
[114] [113] applied to [85].
[115] [114] applied to [15].
[116] [103] applied to [115].
[117] the function of one explicit argument "h._@.Features.3139159517._hygCtx._hyg.40" of type [89], returning [116].
[118] [83] applied to [117].
[119] [3] applied to [65].
[120] [119] applied to [15].
[121] [57] applied to [67].
[122] [121] applied to [31].
[123] the constant Nat.Internal.elimOffset at universe levels (u_1).
[124] the variable bound 8 binders out (0 = nearest).
[125] [3] applied to [124].
[126] [14] applied to [63].
[127] [126] applied to [23].
[128] [125] applied to [127].
[129] [62] applied to [128].
[130] [129] applied to [38].
[131] [14] applied to [28].
[132] [131] applied to [23].
[133] [125] applied to [132].
[134] [130] applied to [133].
[135] [37] applied to [124].
[136] [135] applied to [33].
[137] [136] applied to [28].
[138] [137] applied to [4].
[139] [134] applied to [138].
[140] [63] applied to [65].
[141] for every explicit argument "h" of type [139], the type [140].
[142] [123] applied to [141].
[143] [142] applied to [63].
[144] [143] applied to [28].
[145] [144] applied to [23].
[146] [145] applied to [15].
[147] [57] applied to [63].
[148] [147] applied to [28].
[149] the constant Eq.ndrec at universe levels (u_1, 1).
[150] [149] applied to [2].
[151] [150] applied to [124].
[152] the variable bound 10 binders out (0 = nearest).
[153] [3] applied to [152].
[154] [153] applied to [15].
[155] the variable bound 11 binders out (0 = nearest).
[156] [3] applied to [155].
[157] [14] applied to [152].
[158] [157] applied to [23].
[159] [156] applied to [158].
[160] [62] applied to [159].
[161] [160] applied to [124].
[162] [156] applied to [31].
[163] [161] applied to [162].
[164] [37] applied to [155].
[165] [164] applied to [65].
[166] [165] applied to [4].
[167] [166] applied to [15].
[168] [163] applied to [167].
[169] the variable bound 9 binders out (0 = nearest).
[170] [152] applied to [169].
[171] for every explicit argument "h" of type [168], the type [170].
[172] for every explicit argument "a._@._internal.0.Features.3139159517._hygCtx._hyg.39" of type [154], the type [171].
[173] the function of one implicit argument "n._@.Features.3139159517._hygCtx._hyg.38" of type [2], returning [172].
[174] [151] applied to [173].
[175] [3] applied to [169].
[176] [175] applied to [124].
[177] [14] applied to [169].
[178] [177] applied to [23].
[179] [153] applied to [178].
[180] [62] applied to [179].
[181] [180] applied to [63].
[182] [181] applied to [179].
[183] [37] applied to [152].
[184] [183] applied to [38].
[185] [184] applied to [169].
[186] [185] applied to [15].
[187] [182] applied to [186].
[188] [149] applied to [159].
[189] [165] applied to [152].
[190] [189] applied to [4].
[191] [188] applied to [190].
[192] [152] applied to [15].
[193] the function of one explicit argument "x._@.Features.3139159517._hygCtx.15.Features.3139159517._hygCtx._hyg.26" of type [159], returning [192].
[194] [191] applied to [193].
[195] [140] applied to [4].
[196] [194] applied to [195].
[197] [196] applied to [124].
[198] the constant Eq.symm at universe levels (1).
[199] [198] applied to [159].
[200] [199] applied to [124].
[201] [200] applied to [190].
[202] the constant eq_of_heq at universe levels (1).
[203] [202] applied to [159].
[204] [203] applied to [124].
[205] [204] applied to [190].
[206] [205] applied to [15].
[207] [201] applied to [206].
[208] [197] applied to [207].
[209] the function of one explicit argument "h._@.Features.3139159517._hygCtx._hyg.45" of type [187], returning [208].
[210] the function of one explicit argument "a._@._internal.0.Features.3139159517._hygCtx._hyg.39" of type [176], returning [209].
[211] [174] applied to [210].
[212] [211] applied to [33].
[213] [212] applied to [15].
[214] [213] applied to [28].
[215] the function of one explicit argument "x._@.Features.3139159517._hygCtx.43.Features.3139159517._hygCtx._hyg.44" of type [148], returning [214].
[216] [146] applied to [215].
[217] the function of one explicit argument "h._@.Features.3139159517._hygCtx._hyg.42" of type [122], returning [216].
[218] the function of one explicit argument "a._@._internal.0.Features.3139159517._hygCtx._hyg.39" of type [120], returning [217].
[219] the function of one implicit argument "n._@.Features.3139159517._hygCtx._hyg.38" of type [2], returning [218].
[220] the function of one explicit argument "a._@._internal.0.Features.3139159517._hygCtx._hyg.37" of type [34], returning [219].
[221] [118] applied to [220].
[222] the constant Eq.refl at universe levels (1).
[223] [222] applied to [2].
[224] [223] applied to [81].
[225] [221] applied to [224].
[226] the constant HEq.refl at universe levels (1).
[227] [35] applied to [81].
[228] [226] applied to [227].
[229] [228] applied to [4].
[230] [225] applied to [229].
[231] the function of one explicit argument "h_1" of type [45], returning [230].
[232] the function of one explicit argument "x._@.Features.3139159517._hygCtx.15.Features.3139159517._hygCtx._hyg.26" of type [32], returning [231].
[233] the function of one explicit argument "motive" of type [27], returning [232].
[234] the function of one implicit argument "n" of type [2], returning [233].
[235] the function of one implicit argument "α" of type [1], returning [234].
The value (proof or definition) of Vec.head.match_1 is [235].
```

## Declaration `Magma.mk`

Axioms used: none.

Universe parameters: u.

```text
[1] the universe Sort (u+1).
[2] the variable bound 0 binders out (0 = nearest).
[3] the variable bound 1 binders out (0 = nearest).
[4] the variable bound 2 binders out (0 = nearest).
[5] for every explicit argument "a._@._internal._hyg.0" of type [3], the type [4].
[6] for every explicit argument "a._@._internal._hyg.0" of type [2], the type [5].
[7] the constant Magma at universe levels (u).
[8] [7] applied to [3].
[9] for every explicit argument "op" of type [6], the type [8].
[10] for every implicit argument "α" of type [1], the type [9].
The type (statement) of Magma.mk is [10].
```

## Declaration `CommMagma.mk`

Axioms used: none.

Universe parameters: u.

```text
[1] the universe Sort (u+1).
[2] the constant Magma at universe levels (u).
[3] the variable bound 0 binders out (0 = nearest).
[4] [2] applied to [3].
[5] the variable bound 1 binders out (0 = nearest).
[6] the variable bound 2 binders out (0 = nearest).
[7] the constant Eq at universe levels ((u+1)).
[8] the variable bound 3 binders out (0 = nearest).
[9] [7] applied to [8].
[10] the constant Magma.op at universe levels (u).
[11] [10] applied to [8].
[12] [11] applied to [6].
[13] [12] applied to [5].
[14] [13] applied to [3].
[15] [9] applied to [14].
[16] [12] applied to [3].
[17] [16] applied to [5].
[18] [15] applied to [17].
[19] for every explicit argument "b" of type [6], the type [18].
[20] for every explicit argument "a" of type [5], the type [19].
[21] the constant CommMagma at universe levels (u).
[22] [21] applied to [6].
[23] for every explicit argument "comm" of type [20], the type [22].
[24] for every instance argument "toMagma" of type [4], the type [23].
[25] for every implicit argument "α" of type [1], the type [24].
The type (statement) of CommMagma.mk is [25].
```

## Declaration `Even.zero`

Axioms used: none.

```text
[1] the constant Even.
[2] the constant OfNat.ofNat at universe levels (0).
[3] the constant Nat.
[4] [2] applied to [3].
[5] the natural number literal 0.
[6] [4] applied to [5].
[7] the constant instOfNatNat.
[8] [7] applied to [5].
[9] [6] applied to [8].
[10] [1] applied to [9].
The type (statement) of Even.zero is [10].
```

## Declaration `Even.succ`

Axioms used: none.

```text
[1] the constant Nat.
[2] the constant Odd.
[3] the variable bound 0 binders out (0 = nearest).
[4] [2] applied to [3].
[5] the constant Even.
[6] the constant HAdd.hAdd at universe levels (0, 0, 0).
[7] [6] applied to [1].
[8] [7] applied to [1].
[9] [8] applied to [1].
[10] the constant instHAdd at universe levels (0).
[11] [10] applied to [1].
[12] the constant instAddNat.
[13] [11] applied to [12].
[14] [9] applied to [13].
[15] the variable bound 1 binders out (0 = nearest).
[16] [14] applied to [15].
[17] the constant OfNat.ofNat at universe levels (0).
[18] [17] applied to [1].
[19] the natural number literal 1.
[20] [18] applied to [19].
[21] the constant instOfNatNat.
[22] [21] applied to [19].
[23] [20] applied to [22].
[24] [16] applied to [23].
[25] [5] applied to [24].
[26] for every explicit argument "a._@._internal._hyg.0" of type [4], the type [25].
[27] for every explicit argument "n" of type [1], the type [26].
The type (statement) of Even.succ is [27].
```

## Declaration `Odd.succ`

Axioms used: none.

```text
[1] the constant Nat.
[2] the constant Even.
[3] the variable bound 0 binders out (0 = nearest).
[4] [2] applied to [3].
[5] the constant Odd.
[6] the constant HAdd.hAdd at universe levels (0, 0, 0).
[7] [6] applied to [1].
[8] [7] applied to [1].
[9] [8] applied to [1].
[10] the constant instHAdd at universe levels (0).
[11] [10] applied to [1].
[12] the constant instAddNat.
[13] [11] applied to [12].
[14] [9] applied to [13].
[15] the variable bound 1 binders out (0 = nearest).
[16] [14] applied to [15].
[17] the constant OfNat.ofNat at universe levels (0).
[18] [17] applied to [1].
[19] the natural number literal 1.
[20] [18] applied to [19].
[21] the constant instOfNatNat.
[22] [21] applied to [19].
[23] [20] applied to [22].
[24] [16] applied to [23].
[25] [5] applied to [24].
[26] for every explicit argument "a._@._internal._hyg.0" of type [4], the type [25].
[27] for every explicit argument "n" of type [1], the type [26].
The type (statement) of Odd.succ is [27].
```

## Declaration `isOdd._f`

Axioms used: none.

```text
[1] the constant Nat.
[2] the constant Nat.below at universe levels (1).
[3] the constant PProd at universe levels (1, 1).
[4] the constant Bool.
[5] [3] applied to [4].
[6] [5] applied to [4].
[7] the function of one explicit argument "t" of type [1], returning [6].
[8] [2] applied to [7].
[9] the variable bound 0 binders out (0 = nearest).
[10] [8] applied to [9].
[11] for every explicit argument "f" of type [10], the type [4].
[12] for every explicit argument "x._@.Features.1926160020._hygCtx._hyg.8" of type [1], the type [11].
The type (statement) of isOdd._f is [12].
[13] the constant isEven.match_1 at universe levels (1).
[14] the function of one explicit argument "x._@.Features.1926160020._hygCtx.8.Features.1926160020._hygCtx._hyg.19" of type [1], returning [11].
[15] [13] applied to [14].
[16] the variable bound 1 binders out (0 = nearest).
[17] [15] applied to [16].
[18] the constant Unit.
[19] the constant OfNat.ofNat at universe levels (0).
[20] [19] applied to [1].
[21] the natural number literal 0.
[22] [20] applied to [21].
[23] the constant instOfNatNat.
[24] [23] applied to [21].
[25] [22] applied to [24].
[26] [8] applied to [25].
[27] the constant Bool.false.
[28] the function of one explicit argument "x._@.Features.1926160020._hygCtx._hyg.65" of type [26], returning [27].
[29] the function of one explicit argument "_" of type [18], returning [28].
[30] [17] applied to [29].
[31] the constant Nat.succ.
[32] [31] applied to [9].
[33] [8] applied to [32].
[34] field number 0 (counting from 0) of the PProd structure [9].
[35] field number 0 (counting from 0) of the PProd structure [34].
[36] the function of one explicit argument "x._@.Features.1926160020._hygCtx._hyg.65" of type [33], returning [35].
[37] the function of one explicit argument "n" of type [1], returning [36].
[38] [30] applied to [37].
[39] [38] applied to [9].
[40] the function of one explicit argument "f" of type [10], returning [39].
[41] the function of one explicit argument "x._@.Features.1926160020._hygCtx._hyg.35" of type [1], returning [40].
The value (proof or definition) of isOdd._f is [41].
```

## Declaration `isEven._f`

Axioms used: none.

```text
[1] the constant Nat.
[2] the constant Nat.below at universe levels (1).
[3] the constant PProd at universe levels (1, 1).
[4] the constant Bool.
[5] [3] applied to [4].
[6] [5] applied to [4].
[7] the function of one explicit argument "t" of type [1], returning [6].
[8] [2] applied to [7].
[9] the variable bound 0 binders out (0 = nearest).
[10] [8] applied to [9].
[11] for every explicit argument "f" of type [10], the type [4].
[12] for every explicit argument "x._@.Features.1926160020._hygCtx._hyg.8" of type [1], the type [11].
The type (statement) of isEven._f is [12].
[13] the constant isEven.match_1 at universe levels (1).
[14] the function of one explicit argument "x._@.Features.1926160020._hygCtx.8.Features.1926160020._hygCtx._hyg.19" of type [1], returning [11].
[15] [13] applied to [14].
[16] the variable bound 1 binders out (0 = nearest).
[17] [15] applied to [16].
[18] the constant Unit.
[19] the constant OfNat.ofNat at universe levels (0).
[20] [19] applied to [1].
[21] the natural number literal 0.
[22] [20] applied to [21].
[23] the constant instOfNatNat.
[24] [23] applied to [21].
[25] [22] applied to [24].
[26] [8] applied to [25].
[27] the constant Bool.true.
[28] the function of one explicit argument "x._@.Features.1926160020._hygCtx._hyg.62" of type [26], returning [27].
[29] the function of one explicit argument "_" of type [18], returning [28].
[30] [17] applied to [29].
[31] the constant Nat.succ.
[32] [31] applied to [9].
[33] [8] applied to [32].
[34] field number 0 (counting from 0) of the PProd structure [9].
[35] field number 1 (counting from 0) of the PProd structure [34].
[36] the function of one explicit argument "x._@.Features.1926160020._hygCtx._hyg.62" of type [33], returning [35].
[37] the function of one explicit argument "n" of type [1], returning [36].
[38] [30] applied to [37].
[39] [38] applied to [9].
[40] the function of one explicit argument "f" of type [10], returning [39].
[41] the function of one explicit argument "x._@.Features.1926160020._hygCtx._hyg.8" of type [1], returning [40].
The value (proof or definition) of isEven._f is [41].
```

## Declaration `Parity._proof_1`

Axioms used: none.

```text
[1] the constant Equivalence at universe levels (1).
[2] the constant Nat.
[3] [1] applied to [2].
[4] the constant Eq at universe levels (1).
[5] [4] applied to [2].
[6] the constant HMod.hMod at universe levels (0, 0, 0).
[7] [6] applied to [2].
[8] [7] applied to [2].
[9] [8] applied to [2].
[10] the constant instHMod at universe levels (0).
[11] [10] applied to [2].
[12] the constant Nat.instMod.
[13] [11] applied to [12].
[14] [9] applied to [13].
[15] the variable bound 1 binders out (0 = nearest).
[16] [14] applied to [15].
[17] the constant OfNat.ofNat at universe levels (0).
[18] [17] applied to [2].
[19] the natural number literal 2.
[20] [18] applied to [19].
[21] the constant instOfNatNat.
[22] [21] applied to [19].
[23] [20] applied to [22].
[24] [16] applied to [23].
[25] [5] applied to [24].
[26] the variable bound 0 binders out (0 = nearest).
[27] [14] applied to [26].
[28] [27] applied to [23].
[29] [25] applied to [28].
[30] the function of one explicit argument "b" of type [2], returning [29].
[31] the function of one explicit argument "a" of type [2], returning [30].
[32] [3] applied to [31].
The type (statement) of Parity._proof_1 is [32].
[33] the constant Equivalence.mk at universe levels (1).
[34] [33] applied to [2].
[35] [34] applied to [31].
[36] the constant rfl at universe levels (1).
[37] [36] applied to [2].
[38] [37] applied to [28].
[39] the function of one explicit argument "x._@.Features.3763650935._hygCtx._hyg.23" of type [2], returning [38].
[40] [35] applied to [39].
[41] the constant Eq.symm at universe levels (1).
[42] [41] applied to [2].
[43] [42] applied to [24].
[44] [43] applied to [28].
[45] the function of one implicit argument "y._@.Features.3763650935._hygCtx._hyg.28" of type [2], returning [44].
[46] the function of one implicit argument "x._@.Features.3763650935._hygCtx._hyg.27" of type [2], returning [45].
[47] [40] applied to [46].
[48] the constant Eq.trans at universe levels (1).
[49] [48] applied to [2].
[50] the variable bound 2 binders out (0 = nearest).
[51] [14] applied to [50].
[52] [51] applied to [23].
[53] [49] applied to [52].
[54] [53] applied to [24].
[55] [54] applied to [28].
[56] the function of one implicit argument "z._@.Features.3763650935._hygCtx._hyg.32" of type [2], returning [55].
[57] the function of one implicit argument "y._@.Features.3763650935._hygCtx._hyg.31" of type [2], returning [56].
[58] the function of one implicit argument "x._@.Features.3763650935._hygCtx._hyg.30" of type [2], returning [57].
[59] [47] applied to [58].
The value (proof or definition) of Parity._proof_1 is [59].
```

## Declaration `Z2.flip._proof_2`

Axioms used: Quot.sound, propext.

```text
[1] the constant Nat.
[2] the constant Eq at universe levels (1).
[3] [2] applied to [1].
[4] the constant HMod.hMod at universe levels (0, 0, 0).
[5] [4] applied to [1].
[6] [5] applied to [1].
[7] [6] applied to [1].
[8] the constant instHMod at universe levels (0).
[9] [8] applied to [1].
[10] the constant Nat.instMod.
[11] [9] applied to [10].
[12] [7] applied to [11].
[13] the variable bound 1 binders out (0 = nearest).
[14] [12] applied to [13].
[15] the constant OfNat.ofNat at universe levels (0).
[16] [15] applied to [1].
[17] the natural number literal 2.
[18] [16] applied to [17].
[19] the constant instOfNatNat.
[20] [19] applied to [17].
[21] [18] applied to [20].
[22] [14] applied to [21].
[23] [3] applied to [22].
[24] the variable bound 0 binders out (0 = nearest).
[25] [12] applied to [24].
[26] [25] applied to [21].
[27] [23] applied to [26].
[28] the constant Quotient at universe levels (1).
[29] [28] applied to [1].
[30] the constant Parity.
[31] [29] applied to [30].
[32] [2] applied to [31].
[33] the constant Quotient.mk at universe levels (1).
[34] [33] applied to [1].
[35] [34] applied to [30].
[36] the constant HAdd.hAdd at universe levels (0, 0, 0).
[37] [36] applied to [1].
[38] [37] applied to [1].
[39] [38] applied to [1].
[40] the constant instHAdd at universe levels (0).
[41] [40] applied to [1].
[42] the constant instAddNat.
[43] [41] applied to [42].
[44] [39] applied to [43].
[45] the variable bound 2 binders out (0 = nearest).
[46] [44] applied to [45].
[47] the natural number literal 1.
[48] [16] applied to [47].
[49] [19] applied to [47].
[50] [48] applied to [49].
[51] [46] applied to [50].
[52] [35] applied to [51].
[53] [32] applied to [52].
[54] [44] applied to [13].
[55] [54] applied to [50].
[56] [35] applied to [55].
[57] [53] applied to [56].
[58] for every explicit argument "h" of type [27], the type [57].
[59] for every explicit argument "b" of type [1], the type [58].
[60] for every explicit argument "a" of type [1], the type [59].
The type (statement) of Z2.flip._proof_2 is [60].
[61] the constant Quotient.sound at universe levels (1).
[62] [61] applied to [1].
[63] [62] applied to [30].
[64] [63] applied to [51].
[65] [64] applied to [55].
[66] [12] applied to [51].
[67] [66] applied to [21].
[68] [3] applied to [67].
[69] [12] applied to [55].
[70] [69] applied to [21].
[71] [68] applied to [70].
[72] the constant Decidable.byContradiction.
[73] [72] applied to [71].
[74] the constant instDecidableEqNat.
[75] [74] applied to [67].
[76] [75] applied to [70].
[77] [73] applied to [76].
[78] the constant Not.
[79] [78] applied to [71].
[80] the constant Z2.flip._proof_1.
[81] the variable bound 3 binders out (0 = nearest).
[82] [80] applied to [81].
[83] [82] applied to [45].
[84] [83] applied to [13].
[85] [84] applied to [24].
[86] the function of one explicit argument "a._@._internal.0.Features.1073836311._hygCtx._hyg.65" of type [79], returning [85].
[87] [77] applied to [86].
[88] letting "this" of type [71] be [87], the term [24].
[89] [65] applied to [88].
[90] the function of one explicit argument "h" of type [27], returning [89].
[91] the function of one explicit argument "b" of type [1], returning [90].
[92] the function of one explicit argument "a" of type [1], returning [91].
The value (proof or definition) of Z2.flip._proof_2 is [92].
```

## Declaration `Infinite._proof_1`

Axioms used: Classical.choice, Quot.sound, propext.

```text
[1] the constant Lean.Order.monotone at universe levels (1, 1).
[2] the constant Nat.
[3] the universe Sort 0.
[4] for every explicit argument "a._@._internal._hyg.0" of type [2], the type [3].
[5] [1] applied to [4].
[6] the constant Lean.Order.CompleteLattice.toPartialOrder at universe levels (1).
[7] the constant Lean.Order.ReverseImplicationOrder.
[8] for every explicit argument "x" of type [2], the type [7].
[9] [6] applied to [8].
[10] the constant Lean.Order.instCompleteLatticePi at universe levels (1, 1).
[11] [10] applied to [2].
[12] the function of one explicit argument "x" of type [2], returning [7].
[13] [11] applied to [12].
[14] the constant Lean.Order.ReverseImplicationOrder.instCompleteLattice.
[15] the function of one explicit argument "a._@._internal._hyg.0" of type [2], returning [14].
[16] [13] applied to [15].
[17] [9] applied to [16].
[18] [5] applied to [17].
[19] [18] applied to [4].
[20] the constant Lean.Order.instOrderPi at universe levels (1, 1).
[21] [20] applied to [2].
[22] the function of one explicit argument "x" of type [2], returning [3].
[23] [21] applied to [22].
[24] [6] applied to [7].
[25] [24] applied to [14].
[26] the function of one explicit argument "x" of type [2], returning [25].
[27] [23] applied to [26].
[28] [19] applied to [27].
[29] the variable bound 1 binders out (0 = nearest).
[30] the constant HAdd.hAdd at universe levels (0, 0, 0).
[31] [30] applied to [2].
[32] [31] applied to [2].
[33] [32] applied to [2].
[34] the constant instHAdd at universe levels (0).
[35] [34] applied to [2].
[36] the constant instAddNat.
[37] [35] applied to [36].
[38] [33] applied to [37].
[39] the variable bound 0 binders out (0 = nearest).
[40] [38] applied to [39].
[41] the constant OfNat.ofNat at universe levels (0).
[42] [41] applied to [2].
[43] the natural number literal 1.
[44] [42] applied to [43].
[45] the constant instOfNatNat.
[46] [45] applied to [43].
[47] [44] applied to [46].
[48] [40] applied to [47].
[49] [29] applied to [48].
[50] the function of one explicit argument "a._@._internal._hyg.0" of type [2], returning [49].
[51] the function of one explicit argument "f._@.Features.1972938746._hygCtx._hyg.31" of type [4], returning [50].
[52] [28] applied to [51].
The type (statement) of Infinite._proof_1 is [52].
[53] the constant Lean.Order.monotone_of_monotone_apply at universe levels (1, 1, 1).
[54] [53] applied to [2].
[55] [54] applied to [22].
[56] [55] applied to [4].
[57] [56] applied to [17].
[58] [12] applied to [39].
[59] [6] applied to [58].
[60] [15] applied to [39].
[61] [59] applied to [60].
[62] the function of one explicit argument "x" of type [2], returning [61].
[63] [57] applied to [62].
[64] [63] applied to [51].
[65] the constant Lean.Order.monotone_apply at universe levels (1, 1, 1).
[66] [65] applied to [2].
[67] [66] applied to [12].
[68] [67] applied to [4].
[69] [68] applied to [17].
[70] [69] applied to [62].
[71] [70] applied to [48].
[72] the function of one explicit argument "x" of type [4], returning [39].
[73] [71] applied to [72].
[74] the constant Lean.Order.monotone_id at universe levels (1).
[75] [74] applied to [4].
[76] [75] applied to [17].
[77] [73] applied to [76].
[78] the function of one explicit argument "a._@._internal._hyg.0" of type [2], returning [77].
[79] [64] applied to [78].
The value (proof or definition) of Infinite._proof_1 is [79].
```

## Declaration `Z2.flip_flip._proof_1_1`

Axioms used: Quot.sound, propext.

```text
[1] the constant Nat.
[2] the constant Not.
[3] the constant Eq at universe levels (1).
[4] [3] applied to [1].
[5] the constant HMod.hMod at universe levels (0, 0, 0).
[6] [5] applied to [1].
[7] [6] applied to [1].
[8] [7] applied to [1].
[9] the constant instHMod at universe levels (0).
[10] [9] applied to [1].
[11] the constant Nat.instMod.
[12] [10] applied to [11].
[13] [8] applied to [12].
[14] the constant HAdd.hAdd at universe levels (0, 0, 0).
[15] [14] applied to [1].
[16] [15] applied to [1].
[17] [16] applied to [1].
[18] the constant instHAdd at universe levels (0).
[19] [18] applied to [1].
[20] the constant instAddNat.
[21] [19] applied to [20].
[22] [17] applied to [21].
[23] the variable bound 0 binders out (0 = nearest).
[24] [22] applied to [23].
[25] the constant OfNat.ofNat at universe levels (0).
[26] [25] applied to [1].
[27] the natural number literal 1.
[28] [26] applied to [27].
[29] the constant instOfNatNat.
[30] [29] applied to [27].
[31] [28] applied to [30].
[32] [24] applied to [31].
[33] [22] applied to [32].
[34] [33] applied to [31].
[35] [13] applied to [34].
[36] the natural number literal 2.
[37] [26] applied to [36].
[38] [29] applied to [36].
[39] [37] applied to [38].
[40] [35] applied to [39].
[41] [4] applied to [40].
[42] [13] applied to [23].
[43] [42] applied to [39].
[44] [41] applied to [43].
[45] [2] applied to [44].
[46] the constant False.
[47] for every explicit argument "a._@._internal.0.Features.202176086._hygCtx._hyg.47" of type [45], the type [46].
[48] for every explicit argument "n" of type [1], the type [47].
The type (statement) of Z2.flip_flip._proof_1_1 is [48].
[49] the constant Or.elim.
[50] the constant LT.lt at universe levels (0).
[51] [50] applied to [1].
[52] the constant instLTNat.
[53] [51] applied to [52].
[54] the variable bound 1 binders out (0 = nearest).
[55] [22] applied to [54].
[56] [55] applied to [31].
[57] [22] applied to [56].
[58] [57] applied to [31].
[59] [13] applied to [58].
[60] [59] applied to [39].
[61] [53] applied to [60].
[62] [13] applied to [54].
[63] [62] applied to [39].
[64] [61] applied to [63].
[65] [49] applied to [64].
[66] the constant GT.gt at universe levels (0).
[67] [66] applied to [1].
[68] [67] applied to [52].
[69] [68] applied to [60].
[70] [69] applied to [63].
[71] [65] applied to [70].
[72] [71] applied to [46].
[73] the constant Nat.lt_or_gt_of_ne.
[74] [73] applied to [60].
[75] [74] applied to [63].
[76] [75] applied to [23].
[77] [72] applied to [76].
[78] the constant Lean.Omega.Constraint.not_sat'_of_isImpossible.
[79] the constant Lean.Omega.Constraint.mk.
[80] the constant Option.some at universe levels (0).
[81] the constant Int.
[82] [80] applied to [81].
[83] the constant Neg.neg at universe levels (0).
[84] [83] applied to [81].
[85] the constant Int.instNegInt.
[86] [84] applied to [85].
[87] [25] applied to [81].
[88] [87] applied to [27].
[89] the constant instOfNat.
[90] [89] applied to [27].
[91] [88] applied to [90].
[92] [86] applied to [91].
[93] [82] applied to [92].
[94] [79] applied to [93].
[95] [87] applied to [36].
[96] [89] applied to [36].
[97] [95] applied to [96].
[98] [86] applied to [97].
[99] [82] applied to [98].
[100] [94] applied to [99].
[101] [78] applied to [100].
[102] the constant of_decide_eq_true.
[103] the constant Bool.
[104] [3] applied to [103].
[105] the constant Lean.Omega.Constraint.isImpossible.
[106] [105] applied to [100].
[107] [104] applied to [106].
[108] the constant Bool.true.
[109] [107] applied to [108].
[110] [102] applied to [109].
[111] the constant instDecidableEqBool.
[112] [111] applied to [106].
[113] [112] applied to [108].
[114] [110] applied to [113].
[115] the constant id at universe levels (0).
[116] the constant Decidable.decide.
[117] [116] applied to [109].
[118] [117] applied to [113].
[119] [104] applied to [118].
[120] [119] applied to [108].
[121] [115] applied to [120].
[122] the constant Eq.refl at universe levels (1).
[123] [122] applied to [103].
[124] [123] applied to [108].
[125] [121] applied to [124].
[126] [114] applied to [125].
[127] [101] applied to [126].
[128] the constant List.cons at universe levels (0).
[129] [128] applied to [81].
[130] the natural number literal 0.
[131] [87] applied to [130].
[132] [89] applied to [130].
[133] [131] applied to [132].
[134] [129] applied to [133].
[135] [129] applied to [91].
[136] [129] applied to [92].
[137] the constant List.nil at universe levels (0).
[138] [137] applied to [81].
[139] [136] applied to [138].
[140] [135] applied to [139].
[141] [134] applied to [140].
[142] [127] applied to [141].
[143] the constant Lean.Omega.Coeffs.ofList.
[144] the constant Nat.cast at universe levels (0).
[145] [144] applied to [81].
[146] the constant instNatCastInt.
[147] [145] applied to [146].
[148] the variable bound 2 binders out (0 = nearest).
[149] [147] applied to [148].
[150] [129] applied to [149].
[151] the constant HDiv.hDiv at universe levels (0, 0, 0).
[152] [151] applied to [81].
[153] [152] applied to [81].
[154] [153] applied to [81].
[155] the constant instHDiv at universe levels (0).
[156] [155] applied to [81].
[157] the constant Int.instDiv.
[158] [156] applied to [157].
[159] [154] applied to [158].
[160] [159] applied to [149].
[161] [160] applied to [97].
[162] [129] applied to [161].
[163] [22] applied to [148].
[164] [163] applied to [31].
[165] [22] applied to [164].
[166] [165] applied to [31].
[167] [147] applied to [166].
[168] [159] applied to [167].
[169] [168] applied to [97].
[170] [129] applied to [169].
[171] [170] applied to [138].
[172] [162] applied to [171].
[173] [150] applied to [172].
[174] [143] applied to [173].
[175] [142] applied to [174].
[176] the constant Lean.Omega.Constraint.combine_sat'.
[177] [94] applied to [93].
[178] [176] applied to [177].
[179] the constant Option.none at universe levels (0).
[180] [179] applied to [81].
[181] [79] applied to [180].
[182] [181] applied to [99].
[183] [178] applied to [182].
[184] [183] applied to [141].
[185] [184] applied to [174].
[186] the constant Lean.Omega.tidy_sat.
[187] [82] applied to [91].
[188] [79] applied to [187].
[189] the natural number literal 3.
[190] [87] applied to [189].
[191] [89] applied to [189].
[192] [190] applied to [191].
[193] [82] applied to [192].
[194] [188] applied to [193].
[195] [186] applied to [194].
[196] [129] applied to [98].
[197] [129] applied to [97].
[198] [197] applied to [138].
[199] [196] applied to [198].
[200] [134] applied to [199].
[201] [195] applied to [200].
[202] [201] applied to [174].
[203] the constant Lean.Omega.combo_sat'.
[204] [82] applied to [133].
[205] [79] applied to [204].
[206] [205] applied to [187].
[207] [203] applied to [206].
[208] [79] applied to [99].
[209] [208] applied to [93].
[210] [207] applied to [209].
[211] [210] applied to [91].
[212] [196] applied to [138].
[213] [135] applied to [212].
[214] [211] applied to [213].
[215] [214] applied to [92].
[216] [134] applied to [212].
[217] [135] applied to [216].
[218] [215] applied to [217].
[219] [218] applied to [174].
[220] [181] applied to [187].
[221] [176] applied to [220].
[222] [205] applied to [180].
[223] [221] applied to [222].
[224] [223] applied to [213].
[225] [224] applied to [174].
[226] [94] applied to [180].
[227] [186] applied to [226].
[228] [136] applied to [198].
[229] [227] applied to [228].
[230] [229] applied to [174].
[231] the constant Lean.Omega.Constraint.addInequality_sat.
[232] [231] applied to [91].
[233] [232] applied to [228].
[234] [233] applied to [174].
[235] the constant le_of_le_of_eq at universe levels (0).
[236] [235] applied to [81].
[237] [236] applied to [133].
[238] the constant HSub.hSub at universe levels (0, 0, 0).
[239] [238] applied to [81].
[240] [239] applied to [81].
[241] [240] applied to [81].
[242] the constant instHSub at universe levels (0).
[243] [242] applied to [81].
[244] the constant Int.instSub.
[245] [243] applied to [244].
[246] [241] applied to [245].
[247] [14] applied to [81].
[248] [247] applied to [81].
[249] [248] applied to [81].
[250] [18] applied to [81].
[251] the constant Int.instAdd.
[252] [250] applied to [251].
[253] [249] applied to [252].
[254] the constant HMul.hMul at universe levels (0, 0, 0).
[255] [254] applied to [81].
[256] [255] applied to [81].
[257] [256] applied to [81].
[258] the constant instHMul at universe levels (0).
[259] [258] applied to [81].
[260] the constant Int.instMul.
[261] [259] applied to [260].
[262] [257] applied to [261].
[263] [262] applied to [97].
[264] [263] applied to [161].
[265] [253] applied to [264].
[266] [265] applied to [97].
[267] [246] applied to [266].
[268] [253] applied to [149].
[269] [268] applied to [91].
[270] [267] applied to [269].
[271] [237] applied to [270].
[272] the constant Lean.Omega.LinearCombo.eval.
[273] the constant Lean.Omega.LinearCombo.
[274] [238] applied to [273].
[275] [274] applied to [273].
[276] [275] applied to [273].
[277] [242] applied to [273].
[278] the constant Lean.Omega.LinearCombo.instSub.
[279] [277] applied to [278].
[280] [276] applied to [279].
[281] the constant Lean.Omega.LinearCombo.mk.
[282] [281] applied to [97].
[283] [134] applied to [198].
[284] [282] applied to [283].
[285] [280] applied to [284].
[286] [281] applied to [91].
[287] [135] applied to [138].
[288] [286] applied to [287].
[289] [285] applied to [288].
[290] [272] applied to [289].
[291] [290] applied to [174].
[292] [271] applied to [291].
[293] the constant Int.instLEInt.
[294] [292] applied to [293].
[295] the constant Int.sub_nonneg_of_le.
[296] [295] applied to [266].
[297] [296] applied to [269].
[298] the constant Int.add_one_le_of_lt.
[299] [298] applied to [149].
[300] [299] applied to [266].
[301] the constant Int.lt_mul_ediv_self_add.
[302] [301] applied to [149].
[303] [302] applied to [97].
[304] [50] applied to [81].
[305] the constant Int.instLTInt.
[306] [304] applied to [305].
[307] [306] applied to [133].
[308] [307] applied to [97].
[309] [102] applied to [308].
[310] the constant Int.decLt.
[311] [310] applied to [133].
[312] [311] applied to [97].
[313] [309] applied to [312].
[314] [116] applied to [308].
[315] [314] applied to [312].
[316] [104] applied to [315].
[317] [316] applied to [108].
[318] [115] applied to [317].
[319] [318] applied to [124].
[320] [313] applied to [319].
[321] [303] applied to [320].
[322] [300] applied to [321].
[323] [297] applied to [322].
[324] [294] applied to [323].
[325] the constant Eq.trans at universe levels (1).
[326] [325] applied to [81].
[327] [326] applied to [270].
[328] [14] applied to [273].
[329] [328] applied to [273].
[330] [329] applied to [273].
[331] [18] applied to [273].
[332] the constant Lean.Omega.LinearCombo.instAdd.
[333] [331] applied to [332].
[334] [330] applied to [333].
[335] [281] applied to [133].
[336] [335] applied to [283].
[337] [334] applied to [336].
[338] [282] applied to [138].
[339] [337] applied to [338].
[340] [272] applied to [339].
[341] [340] applied to [174].
[342] [246] applied to [341].
[343] [335] applied to [287].
[344] [334] applied to [343].
[345] [286] applied to [138].
[346] [344] applied to [345].
[347] [272] applied to [346].
[348] [347] applied to [174].
[349] [342] applied to [348].
[350] [327] applied to [349].
[351] [350] applied to [291].
[352] the constant Lean.Omega.Int.sub_congr.
[353] [352] applied to [266].
[354] [353] applied to [341].
[355] [354] applied to [269].
[356] [355] applied to [348].
[357] [326] applied to [266].
[358] the constant Lean.Omega.LinearCombo.mul.
[359] [358] applied to [338].
[360] [134] applied to [287].
[361] [335] applied to [360].
[362] [359] applied to [361].
[363] [272] applied to [362].
[364] [363] applied to [174].
[365] [253] applied to [364].
[366] [272] applied to [338].
[367] [366] applied to [174].
[368] [365] applied to [367].
[369] [357] applied to [368].
[370] [369] applied to [341].
[371] the constant Lean.Omega.Int.add_congr.
[372] [371] applied to [264].
[373] [372] applied to [364].
[374] [373] applied to [97].
[375] [374] applied to [367].
[376] [326] applied to [264].
[377] [262] applied to [367].
[378] the constant Lean.Omega.LinearCombo.coordinate.
[379] [378] applied to [31].
[380] [272] applied to [379].
[381] [380] applied to [174].
[382] [377] applied to [381].
[383] [376] applied to [382].
[384] [383] applied to [364].
[385] the constant Lean.Omega.Int.mul_congr.
[386] [385] applied to [97].
[387] [386] applied to [367].
[388] [387] applied to [161].
[389] [388] applied to [381].
[390] [3] applied to [81].
[391] [390] applied to [97].
[392] [391] applied to [367].
[393] [115] applied to [392].
[394] [122] applied to [81].
[395] [394] applied to [97].
[396] [393] applied to [395].
[397] [389] applied to [396].
[398] the constant Eq.symm at universe levels (1).
[399] [398] applied to [81].
[400] [399] applied to [381].
[401] [400] applied to [161].
[402] the constant Lean.Omega.LinearCombo.coordinate_eval_1.
[403] [402] applied to [149].
[404] [403] applied to [161].
[405] [404] applied to [171].
[406] [401] applied to [405].
[407] [397] applied to [406].
[408] [384] applied to [407].
[409] [399] applied to [364].
[410] [272] applied to [361].
[411] [410] applied to [174].
[412] [377] applied to [411].
[413] [409] applied to [412].
[414] the constant Lean.Omega.LinearCombo.mul_eval.
[415] [414] applied to [338].
[416] [415] applied to [361].
[417] [416] applied to [174].
[418] the constant Or.
[419] the constant Lean.Omega.Coeffs.isZero.
[420] [419] applied to [138].
[421] [418] applied to [420].
[422] [419] applied to [360].
[423] [421] applied to [422].
[424] [102] applied to [423].
[425] the constant instDecidableOr.
[426] [425] applied to [420].
[427] [426] applied to [422].
[428] the constant List.decidableBAll at universe levels (0).
[429] [428] applied to [81].
[430] [390] applied to [23].
[431] [430] applied to [133].
[432] the function of one explicit argument "_a" of type [81], returning [431].
[433] [429] applied to [432].
[434] the constant Int.instDecidableEq.
[435] [434] applied to [23].
[436] [435] applied to [133].
[437] the function of one explicit argument "a" of type [81], returning [436].
[438] [433] applied to [437].
[439] [438] applied to [138].
[440] [427] applied to [439].
[441] [438] applied to [360].
[442] [440] applied to [441].
[443] [424] applied to [442].
[444] [116] applied to [423].
[445] [444] applied to [442].
[446] [104] applied to [445].
[447] [446] applied to [108].
[448] [115] applied to [447].
[449] [448] applied to [124].
[450] [443] applied to [449].
[451] [417] applied to [450].
[452] [413] applied to [451].
[453] [408] applied to [452].
[454] [375] applied to [453].
[455] [454] applied to [396].
[456] [370] applied to [455].
[457] [399] applied to [341].
[458] [272] applied to [336].
[459] [458] applied to [174].
[460] [253] applied to [459].
[461] [460] applied to [367].
[462] [457] applied to [461].
[463] the constant Lean.Omega.LinearCombo.add_eval.
[464] [463] applied to [336].
[465] [464] applied to [338].
[466] [465] applied to [174].
[467] [462] applied to [466].
[468] [456] applied to [467].
[469] [356] applied to [468].
[470] [326] applied to [269].
[471] [26] applied to [130].
[472] [29] applied to [130].
[473] [471] applied to [472].
[474] [378] applied to [473].
[475] [272] applied to [474].
[476] [475] applied to [174].
[477] [253] applied to [476].
[478] [272] applied to [345].
[479] [478] applied to [174].
[480] [477] applied to [479].
[481] [470] applied to [480].
[482] [481] applied to [348].
[483] [371] applied to [149].
[484] [483] applied to [476].
[485] [484] applied to [91].
[486] [485] applied to [479].
[487] [399] applied to [476].
[488] [487] applied to [149].
[489] the constant Lean.Omega.LinearCombo.coordinate_eval_0.
[490] [489] applied to [149].
[491] [490] applied to [172].
[492] [488] applied to [491].
[493] [486] applied to [492].
[494] [390] applied to [91].
[495] [494] applied to [479].
[496] [115] applied to [495].
[497] [394] applied to [91].
[498] [496] applied to [497].
[499] [493] applied to [498].
[500] [482] applied to [499].
[501] [399] applied to [348].
[502] [272] applied to [343].
[503] [502] applied to [174].
[504] [253] applied to [503].
[505] [504] applied to [479].
[506] [501] applied to [505].
[507] [463] applied to [343].
[508] [507] applied to [345].
[509] [508] applied to [174].
[510] [506] applied to [509].
[511] [500] applied to [510].
[512] [469] applied to [511].
[513] [351] applied to [512].
[514] [399] applied to [291].
[515] [272] applied to [284].
[516] [515] applied to [174].
[517] [246] applied to [516].
[518] [272] applied to [288].
[519] [518] applied to [174].
[520] [517] applied to [519].
[521] [514] applied to [520].
[522] the constant Lean.Omega.LinearCombo.sub_eval.
[523] [522] applied to [284].
[524] [523] applied to [288].
[525] [524] applied to [174].
[526] [521] applied to [525].
[527] [513] applied to [526].
[528] [324] applied to [527].
[529] [234] applied to [528].
[530] [230] applied to [529].
[531] [225] applied to [530].
[532] [231] applied to [133].
[533] [532] applied to [213].
[534] [533] applied to [174].
[535] [246] applied to [149].
[536] [535] applied to [264].
[537] [237] applied to [536].
[538] [280] applied to [343].
[539] [538] applied to [336].
[540] [272] applied to [539].
[541] [540] applied to [174].
[542] [537] applied to [541].
[543] [542] applied to [293].
[544] [295] applied to [149].
[545] [544] applied to [264].
[546] the constant Int.mul_ediv_self_le.
[547] [546] applied to [149].
[548] [547] applied to [97].
[549] the constant Ne at universe levels (1).
[550] [549] applied to [81].
[551] [550] applied to [97].
[552] [551] applied to [133].
[553] [102] applied to [552].
[554] the constant instDecidableNot.
[555] [391] applied to [133].
[556] [554] applied to [555].
[557] [434] applied to [97].
[558] [557] applied to [133].
[559] [556] applied to [558].
[560] [553] applied to [559].
[561] [116] applied to [552].
[562] [561] applied to [559].
[563] [104] applied to [562].
[564] [563] applied to [108].
[565] [115] applied to [564].
[566] [565] applied to [124].
[567] [560] applied to [566].
[568] [548] applied to [567].
[569] [545] applied to [568].
[570] [543] applied to [569].
[571] [326] applied to [536].
[572] [246] applied to [476].
[573] [572] applied to [364].
[574] [571] applied to [573].
[575] [574] applied to [541].
[576] [352] applied to [149].
[577] [576] applied to [476].
[578] [577] applied to [264].
[579] [578] applied to [364].
[580] [579] applied to [492].
[581] [580] applied to [453].
[582] [575] applied to [581].
[583] [399] applied to [541].
[584] [246] applied to [503].
[585] [584] applied to [459].
[586] [583] applied to [585].
[587] [522] applied to [343].
[588] [587] applied to [336].
[589] [588] applied to [174].
[590] [586] applied to [589].
[591] [582] applied to [590].
[592] [570] applied to [591].
[593] [534] applied to [592].
[594] [531] applied to [593].
[595] [219] applied to [594].
[596] [181] applied to [93].
[597] [176] applied to [596].
[598] [208] applied to [180].
[599] [597] applied to [598].
[600] [599] applied to [217].
[601] [600] applied to [174].
[602] [188] applied to [180].
[603] [186] applied to [602].
[604] [136] applied to [283].
[605] [603] applied to [604].
[606] [605] applied to [174].
[607] [231] applied to [92].
[608] [607] applied to [604].
[609] [608] applied to [174].
[610] [263] applied to [169].
[611] [253] applied to [610].
[612] [611] applied to [97].
[613] [246] applied to [612].
[614] [253] applied to [167].
[615] [614] applied to [91].
[616] [613] applied to [615].
[617] [237] applied to [616].
[618] [134] applied to [283].
[619] [282] applied to [618].
[620] [280] applied to [619].
[621] [281] applied to [192].
[622] [621] applied to [287].
[623] [620] applied to [622].
[624] [272] applied to [623].
[625] [624] applied to [174].
[626] [617] applied to [625].
[627] [626] applied to [293].
[628] [295] applied to [612].
[629] [628] applied to [615].
[630] [298] applied to [167].
[631] [630] applied to [612].
[632] [301] applied to [167].
[633] [632] applied to [97].
[634] [633] applied to [320].
[635] [631] applied to [634].
[636] [629] applied to [635].
[637] [627] applied to [636].
[638] [326] applied to [616].
[639] [335] applied to [618].
[640] [334] applied to [639].
[641] [640] applied to [338].
[642] [272] applied to [641].
[643] [642] applied to [174].
[644] [246] applied to [643].
[645] [282] applied to [287].
[646] [334] applied to [645].
[647] [646] applied to [345].
[648] [272] applied to [647].
[649] [648] applied to [174].
[650] [644] applied to [649].
[651] [638] applied to [650].
[652] [651] applied to [625].
[653] [352] applied to [612].
[654] [653] applied to [643].
[655] [654] applied to [615].
[656] [655] applied to [649].
[657] [326] applied to [612].
[658] [134] applied to [360].
[659] [335] applied to [658].
[660] [359] applied to [659].
[661] [272] applied to [660].
[662] [661] applied to [174].
[663] [253] applied to [662].
[664] [663] applied to [367].
[665] [657] applied to [664].
[666] [665] applied to [643].
[667] [371] applied to [610].
[668] [667] applied to [662].
[669] [668] applied to [97].
[670] [669] applied to [367].
[671] [326] applied to [610].
[672] [378] applied to [39].
[673] [272] applied to [672].
[674] [673] applied to [174].
[675] [377] applied to [674].
[676] [671] applied to [675].
[677] [676] applied to [662].
[678] [387] applied to [169].
[679] [678] applied to [674].
[680] [679] applied to [396].
[681] [399] applied to [674].
[682] [681] applied to [169].
[683] the constant Lean.Omega.LinearCombo.coordinate_eval_2.
[684] [683] applied to [149].
[685] [684] applied to [161].
[686] [685] applied to [169].
[687] [686] applied to [138].
[688] [682] applied to [687].
[689] [680] applied to [688].
[690] [677] applied to [689].
[691] [399] applied to [662].
[692] [272] applied to [659].
[693] [692] applied to [174].
[694] [377] applied to [693].
[695] [691] applied to [694].
[696] [415] applied to [659].
[697] [696] applied to [174].
[698] [419] applied to [658].
[699] [421] applied to [698].
[700] [102] applied to [699].
[701] [426] applied to [698].
[702] [701] applied to [439].
[703] [438] applied to [658].
[704] [702] applied to [703].
[705] [700] applied to [704].
[706] [116] applied to [699].
[707] [706] applied to [704].
[708] [104] applied to [707].
[709] [708] applied to [108].
[710] [115] applied to [709].
[711] [710] applied to [124].
[712] [705] applied to [711].
[713] [697] applied to [712].
[714] [695] applied to [713].
[715] [690] applied to [714].
[716] [670] applied to [715].
[717] [716] applied to [396].
[718] [666] applied to [717].
[719] [399] applied to [643].
[720] [272] applied to [639].
[721] [720] applied to [174].
[722] [253] applied to [721].
[723] [722] applied to [367].
[724] [719] applied to [723].
[725] [463] applied to [639].
[726] [725] applied to [338].
[727] [726] applied to [174].
[728] [724] applied to [727].
[729] [718] applied to [728].
[730] [656] applied to [729].
[731] [326] applied to [615].
[732] [334] applied to [288].
[733] [732] applied to [345].
[734] [272] applied to [733].
[735] [734] applied to [174].
[736] [253] applied to [735].
[737] [736] applied to [479].
[738] [731] applied to [737].
[739] [738] applied to [649].
[740] [371] applied to [167].
[741] [740] applied to [735].
[742] [741] applied to [91].
[743] [742] applied to [479].
[744] [326] applied to [167].
[745] [147] applied to [164].
[746] [253] applied to [745].
[747] [147] applied to [31].
[748] [746] applied to [747].
[749] [744] applied to [748].
[750] [749] applied to [735].
[751] the constant Int.natCast_add.
[752] [751] applied to [164].
[753] [752] applied to [31].
[754] [750] applied to [753].
[755] [326] applied to [748].
[756] [253] applied to [348].
[757] [756] applied to [479].
[758] [755] applied to [757].
[759] [758] applied to [735].
[760] [371] applied to [745].
[761] [760] applied to [348].
[762] [761] applied to [747].
[763] [762] applied to [479].
[764] [326] applied to [745].
[765] [268] applied to [747].
[766] [764] applied to [765].
[767] [766] applied to [348].
[768] [751] applied to [148].
[769] [768] applied to [31].
[770] [767] applied to [769].
[771] [326] applied to [765].
[772] [771] applied to [480].
[773] [772] applied to [348].
[774] [484] applied to [747].
[775] [774] applied to [479].
[776] [775] applied to [492].
[777] [390] applied to [747].
[778] [777] applied to [479].
[779] [115] applied to [778].
[780] [394] applied to [747].
[781] [779] applied to [780].
[782] [776] applied to [781].
[783] [773] applied to [782].
[784] [783] applied to [510].
[785] [770] applied to [784].
[786] [763] applied to [785].
[787] [786] applied to [781].
[788] [759] applied to [787].
[789] [399] applied to [735].
[790] [253] applied to [519].
[791] [790] applied to [479].
[792] [789] applied to [791].
[793] [463] applied to [288].
[794] [793] applied to [345].
[795] [794] applied to [174].
[796] [792] applied to [795].
[797] [788] applied to [796].
[798] [754] applied to [797].
[799] [743] applied to [798].
[800] [799] applied to [498].
[801] [739] applied to [800].
[802] [399] applied to [649].
[803] [272] applied to [645].
[804] [803] applied to [174].
[805] [253] applied to [804].
[806] [805] applied to [479].
[807] [802] applied to [806].
[808] [463] applied to [645].
[809] [808] applied to [345].
[810] [809] applied to [174].
[811] [807] applied to [810].
[812] [801] applied to [811].
[813] [730] applied to [812].
[814] [652] applied to [813].
[815] [399] applied to [625].
[816] [272] applied to [619].
[817] [816] applied to [174].
[818] [246] applied to [817].
[819] [272] applied to [622].
[820] [819] applied to [174].
[821] [818] applied to [820].
[822] [815] applied to [821].
[823] [522] applied to [619].
[824] [823] applied to [622].
[825] [824] applied to [174].
[826] [822] applied to [825].
[827] [814] applied to [826].
[828] [637] applied to [827].
[829] [609] applied to [828].
[830] [606] applied to [829].
[831] [601] applied to [830].
[832] [231] applied to [97].
[833] [832] applied to [217].
[834] [833] applied to [174].
[835] [246] applied to [167].
[836] [835] applied to [610].
[837] [237] applied to [836].
[838] [280] applied to [645].
[839] [838] applied to [639].
[840] [272] applied to [839].
[841] [840] applied to [174].
[842] [837] applied to [841].
[843] [842] applied to [293].
[844] [295] applied to [167].
[845] [844] applied to [610].
[846] [546] applied to [167].
[847] [846] applied to [97].
[848] [847] applied to [567].
[849] [845] applied to [848].
[850] [843] applied to [849].
[851] [326] applied to [836].
[852] [246] applied to [735].
[853] [852] applied to [662].
[854] [851] applied to [853].
[855] [854] applied to [841].
[856] [352] applied to [167].
[857] [856] applied to [735].
[858] [857] applied to [610].
[859] [858] applied to [662].
[860] [859] applied to [798].
[861] [860] applied to [715].
[862] [855] applied to [861].
[863] [399] applied to [841].
[864] [246] applied to [804].
[865] [864] applied to [721].
[866] [863] applied to [865].
[867] [522] applied to [645].
[868] [867] applied to [639].
[869] [868] applied to [174].
[870] [866] applied to [869].
[871] [862] applied to [870].
[872] [850] applied to [871].
[873] [834] applied to [872].
[874] [831] applied to [873].
[875] [595] applied to [874].
[876] [202] applied to [875].
[877] [185] applied to [876].
[878] [79] applied to [193].
[879] [878] applied to [180].
[880] [186] applied to [879].
[881] [880] applied to [200].
[882] [881] applied to [174].
[883] [86] applied to [192].
[884] [231] applied to [883].
[885] [884] applied to [200].
[886] [885] applied to [174].
[887] [13] applied to [148].
[888] [887] applied to [39].
[889] [147] applied to [888].
[890] [246] applied to [889].
[891] [13] applied to [166].
[892] [891] applied to [39].
[893] [147] applied to [892].
[894] [253] applied to [893].
[895] [894] applied to [91].
[896] [890] applied to [895].
[897] [237] applied to [896].
[898] [335] applied to [213].
[899] [280] applied to [898].
[900] [621] applied to [217].
[901] [899] applied to [900].
[902] [272] applied to [901].
[903] [902] applied to [174].
[904] [897] applied to [903].
[905] [904] applied to [293].
[906] [295] applied to [889].
[907] [906] applied to [895].
[908] [298] applied to [893].
[909] [908] applied to [889].
[910] the constant Lean.Omega.Int.ofNat_lt_of_lt.
[911] [910] applied to [892].
[912] [911] applied to [888].
[913] [912] applied to [23].
[914] [909] applied to [913].
[915] [907] applied to [914].
[916] [905] applied to [915].
[917] [326] applied to [896].
[918] [246] applied to [541].
[919] [282] applied to [217].
[920] [334] applied to [919].
[921] [920] applied to [345].
[922] [272] applied to [921].
[923] [922] applied to [174].
[924] [918] applied to [923].
[925] [917] applied to [924].
[926] [925] applied to [903].
[927] [352] applied to [889].
[928] [927] applied to [541].
[929] [928] applied to [895].
[930] [929] applied to [923].
[931] [326] applied to [889].
[932] [5] applied to [81].
[933] [932] applied to [81].
[934] [933] applied to [81].
[935] [9] applied to [81].
[936] the constant Int.instMod.
[937] [935] applied to [936].
[938] [934] applied to [937].
[939] [938] applied to [149].
[940] [147] applied to [39].
[941] [939] applied to [940].
[942] [931] applied to [941].
[943] [942] applied to [541].
[944] the constant Int.natCast_emod.
[945] [944] applied to [148].
[946] [945] applied to [39].
[947] [943] applied to [946].
[948] [939] applied to [97].
[949] [326] applied to [948].
[950] [949] applied to [536].
[951] [950] applied to [541].
[952] the constant Int.emod_def.
[953] [952] applied to [149].
[954] [953] applied to [97].
[955] [951] applied to [954].
[956] [955] applied to [591].
[957] [947] applied to [956].
[958] [930] applied to [957].
[959] [326] applied to [895].
[960] [253] applied to [841].
[961] [960] applied to [479].
[962] [959] applied to [961].
[963] [962] applied to [923].
[964] [371] applied to [893].
[965] [964] applied to [841].
[966] [965] applied to [91].
[967] [966] applied to [479].
[968] [326] applied to [893].
[969] [938] applied to [167].
[970] [969] applied to [940].
[971] [968] applied to [970].
[972] [971] applied to [841].
[973] [944] applied to [166].
[974] [973] applied to [39].
[975] [972] applied to [974].
[976] [969] applied to [97].
[977] [326] applied to [976].
[978] [977] applied to [836].
[979] [978] applied to [841].
[980] [952] applied to [167].
[981] [980] applied to [97].
[982] [979] applied to [981].
[983] [982] applied to [871].
[984] [975] applied to [983].
[985] [967] applied to [984].
[986] [985] applied to [498].
[987] [963] applied to [986].
[988] [399] applied to [923].
[989] [272] applied to [919].
[990] [989] applied to [174].
[991] [253] applied to [990].
[992] [991] applied to [479].
[993] [988] applied to [992].
[994] [463] applied to [919].
[995] [994] applied to [345].
[996] [995] applied to [174].
[997] [993] applied to [996].
[998] [987] applied to [997].
[999] [958] applied to [998].
[1000] [926] applied to [999].
[1001] [399] applied to [903].
[1002] [272] applied to [898].
[1003] [1002] applied to [174].
[1004] [246] applied to [1003].
[1005] [272] applied to [900].
[1006] [1005] applied to [174].
[1007] [1004] applied to [1006].
[1008] [1001] applied to [1007].
[1009] [522] applied to [898].
[1010] [1009] applied to [900].
[1011] [1010] applied to [174].
[1012] [1008] applied to [1011].
[1013] [1000] applied to [1012].
[1014] [916] applied to [1013].
[1015] [886] applied to [1014].
[1016] [882] applied to [1015].
[1017] [877] applied to [1016].
[1018] [175] applied to [1017].
[1019] the function of one explicit argument "h₁" of type [64], returning [1018].
[1020] [77] applied to [1019].
[1021] [188] applied to [204].
[1022] [78] applied to [1021].
[1023] [105] applied to [1021].
[1024] [104] applied to [1023].
[1025] [1024] applied to [108].
[1026] [102] applied to [1025].
[1027] [111] applied to [1023].
[1028] [1027] applied to [108].
[1029] [1026] applied to [1028].
[1030] [116] applied to [1025].
[1031] [1030] applied to [1028].
[1032] [104] applied to [1031].
[1033] [1032] applied to [108].
[1034] [115] applied to [1033].
[1035] [1034] applied to [124].
[1036] [1029] applied to [1035].
[1037] [1022] applied to [1036].
[1038] [1037] applied to [141].
[1039] [162] applied to [138].
[1040] [170] applied to [1039].
[1041] [150] applied to [1040].
[1042] [143] applied to [1041].
[1043] [1038] applied to [1042].
[1044] [188] applied to [187].
[1045] [176] applied to [1044].
[1046] [181] applied to [204].
[1047] [1045] applied to [1046].
[1048] [1047] applied to [141].
[1049] [1048] applied to [1042].
[1050] [82] applied to [883].
[1051] [79] applied to [1050].
[1052] [1051] applied to [93].
[1053] [186] applied to [1052].
[1054] [1053] applied to [200].
[1055] [1054] applied to [1042].
[1056] [203] applied to [209].
[1057] [1056] applied to [206].
[1058] [1057] applied to [91].
[1059] [1058] applied to [213].
[1060] [1059] applied to [92].
[1061] [1060] applied to [217].
[1062] [1061] applied to [1042].
[1063] [599] applied to [213].
[1064] [1063] applied to [1042].
[1065] [603] applied to [228].
[1066] [1065] applied to [1042].
[1067] [607] applied to [228].
[1068] [1067] applied to [1042].
[1069] [285] applied to [622].
[1070] [272] applied to [1069].
[1071] [1070] applied to [1042].
[1072] [617] applied to [1071].
[1073] [1072] applied to [293].
[1074] [1073] applied to [636].
[1075] [340] applied to [1042].
[1076] [246] applied to [1075].
[1077] [648] applied to [1042].
[1078] [1076] applied to [1077].
[1079] [638] applied to [1078].
[1080] [1079] applied to [1071].
[1081] [653] applied to [1075].
[1082] [1081] applied to [615].
[1083] [1082] applied to [1077].
[1084] [363] applied to [1042].
[1085] [253] applied to [1084].
[1086] [366] applied to [1042].
[1087] [1085] applied to [1086].
[1088] [657] applied to [1087].
[1089] [1088] applied to [1075].
[1090] [667] applied to [1084].
[1091] [1090] applied to [97].
[1092] [1091] applied to [1086].
[1093] [262] applied to [1086].
[1094] [380] applied to [1042].
[1095] [1093] applied to [1094].
[1096] [671] applied to [1095].
[1097] [1096] applied to [1084].
[1098] [386] applied to [1086].
[1099] [1098] applied to [169].
[1100] [1099] applied to [1094].
[1101] [391] applied to [1086].
[1102] [115] applied to [1101].
[1103] [1102] applied to [395].
[1104] [1100] applied to [1103].
[1105] [399] applied to [1094].
[1106] [1105] applied to [169].
[1107] [403] applied to [169].
[1108] [1107] applied to [1039].
[1109] [1106] applied to [1108].
[1110] [1104] applied to [1109].
[1111] [1097] applied to [1110].
[1112] [399] applied to [1084].
[1113] [410] applied to [1042].
[1114] [1093] applied to [1113].
[1115] [1112] applied to [1114].
[1116] [416] applied to [1042].
[1117] [1116] applied to [450].
[1118] [1115] applied to [1117].
[1119] [1111] applied to [1118].
[1120] [1092] applied to [1119].
[1121] [1120] applied to [1103].
[1122] [1089] applied to [1121].
[1123] [399] applied to [1075].
[1124] [458] applied to [1042].
[1125] [253] applied to [1124].
[1126] [1125] applied to [1086].
[1127] [1123] applied to [1126].
[1128] [465] applied to [1042].
[1129] [1127] applied to [1128].
[1130] [1122] applied to [1129].
[1131] [1083] applied to [1130].
[1132] [734] applied to [1042].
[1133] [253] applied to [1132].
[1134] [478] applied to [1042].
[1135] [1133] applied to [1134].
[1136] [731] applied to [1135].
[1137] [1136] applied to [1077].
[1138] [740] applied to [1132].
[1139] [1138] applied to [91].
[1140] [1139] applied to [1134].
[1141] [749] applied to [1132].
[1142] [1141] applied to [753].
[1143] [347] applied to [1042].
[1144] [253] applied to [1143].
[1145] [1144] applied to [1134].
[1146] [755] applied to [1145].
[1147] [1146] applied to [1132].
[1148] [760] applied to [1143].
[1149] [1148] applied to [747].
[1150] [1149] applied to [1134].
[1151] [766] applied to [1143].
[1152] [1151] applied to [769].
[1153] [475] applied to [1042].
[1154] [253] applied to [1153].
[1155] [1154] applied to [1134].
[1156] [771] applied to [1155].
[1157] [1156] applied to [1143].
[1158] [483] applied to [1153].
[1159] [1158] applied to [747].
[1160] [1159] applied to [1134].
[1161] [399] applied to [1153].
[1162] [1161] applied to [149].
[1163] [490] applied to [1040].
[1164] [1162] applied to [1163].
[1165] [1160] applied to [1164].
[1166] [777] applied to [1134].
[1167] [115] applied to [1166].
[1168] [1167] applied to [780].
[1169] [1165] applied to [1168].
[1170] [1157] applied to [1169].
[1171] [399] applied to [1143].
[1172] [502] applied to [1042].
[1173] [253] applied to [1172].
[1174] [1173] applied to [1134].
[1175] [1171] applied to [1174].
[1176] [508] applied to [1042].
[1177] [1175] applied to [1176].
[1178] [1170] applied to [1177].
[1179] [1152] applied to [1178].
[1180] [1150] applied to [1179].
[1181] [1180] applied to [1168].
[1182] [1147] applied to [1181].
[1183] [399] applied to [1132].
[1184] [518] applied to [1042].
[1185] [253] applied to [1184].
[1186] [1185] applied to [1134].
[1187] [1183] applied to [1186].
[1188] [794] applied to [1042].
[1189] [1187] applied to [1188].
[1190] [1182] applied to [1189].
[1191] [1142] applied to [1190].
[1192] [1140] applied to [1191].
[1193] [494] applied to [1134].
[1194] [115] applied to [1193].
[1195] [1194] applied to [497].
[1196] [1192] applied to [1195].
[1197] [1137] applied to [1196].
[1198] [399] applied to [1077].
[1199] [803] applied to [1042].
[1200] [253] applied to [1199].
[1201] [1200] applied to [1134].
[1202] [1198] applied to [1201].
[1203] [809] applied to [1042].
[1204] [1202] applied to [1203].
[1205] [1197] applied to [1204].
[1206] [1131] applied to [1205].
[1207] [1080] applied to [1206].
[1208] [399] applied to [1071].
[1209] [515] applied to [1042].
[1210] [246] applied to [1209].
[1211] [819] applied to [1042].
[1212] [1210] applied to [1211].
[1213] [1208] applied to [1212].
[1214] [523] applied to [622].
[1215] [1214] applied to [1042].
[1216] [1213] applied to [1215].
[1217] [1207] applied to [1216].
[1218] [1074] applied to [1217].
[1219] [1068] applied to [1218].
[1220] [1066] applied to [1219].
[1221] [1064] applied to [1220].
[1222] [832] applied to [213].
[1223] [1222] applied to [1042].
[1224] [838] applied to [336].
[1225] [272] applied to [1224].
[1226] [1225] applied to [1042].
[1227] [837] applied to [1226].
[1228] [1227] applied to [293].
[1229] [1228] applied to [849].
[1230] [246] applied to [1132].
[1231] [1230] applied to [1084].
[1232] [851] applied to [1231].
[1233] [1232] applied to [1226].
[1234] [856] applied to [1132].
[1235] [1234] applied to [610].
[1236] [1235] applied to [1084].
[1237] [1236] applied to [1191].
[1238] [1237] applied to [1119].
[1239] [1233] applied to [1238].
[1240] [399] applied to [1226].
[1241] [246] applied to [1199].
[1242] [1241] applied to [1124].
[1243] [1240] applied to [1242].
[1244] [867] applied to [336].
[1245] [1244] applied to [1042].
[1246] [1243] applied to [1245].
[1247] [1239] applied to [1246].
[1248] [1229] applied to [1247].
[1249] [1223] applied to [1248].
[1250] [1221] applied to [1249].
[1251] [1062] applied to [1250].
[1252] [223] applied to [217].
[1253] [1252] applied to [1042].
[1254] [227] applied to [604].
[1255] [1254] applied to [1042].
[1256] [232] applied to [604].
[1257] [1256] applied to [1042].
[1258] [620] applied to [288].
[1259] [272] applied to [1258].
[1260] [1259] applied to [1042].
[1261] [271] applied to [1260].
[1262] [1261] applied to [293].
[1263] [1262] applied to [323].
[1264] [642] applied to [1042].
[1265] [246] applied to [1264].
[1266] [1265] applied to [1143].
[1267] [327] applied to [1266].
[1268] [1267] applied to [1260].
[1269] [353] applied to [1264].
[1270] [1269] applied to [269].
[1271] [1270] applied to [1143].
[1272] [661] applied to [1042].
[1273] [253] applied to [1272].
[1274] [1273] applied to [1086].
[1275] [357] applied to [1274].
[1276] [1275] applied to [1264].
[1277] [372] applied to [1272].
[1278] [1277] applied to [97].
[1279] [1278] applied to [1086].
[1280] [673] applied to [1042].
[1281] [1093] applied to [1280].
[1282] [376] applied to [1281].
[1283] [1282] applied to [1272].
[1284] [1098] applied to [161].
[1285] [1284] applied to [1280].
[1286] [1285] applied to [1103].
[1287] [399] applied to [1280].
[1288] [1287] applied to [161].
[1289] [684] applied to [169].
[1290] [1289] applied to [161].
[1291] [1290] applied to [138].
[1292] [1288] applied to [1291].
[1293] [1286] applied to [1292].
[1294] [1283] applied to [1293].
[1295] [399] applied to [1272].
[1296] [692] applied to [1042].
[1297] [1093] applied to [1296].
[1298] [1295] applied to [1297].
[1299] [696] applied to [1042].
[1300] [1299] applied to [712].
[1301] [1298] applied to [1300].
[1302] [1294] applied to [1301].
[1303] [1279] applied to [1302].
[1304] [1303] applied to [1103].
[1305] [1276] applied to [1304].
[1306] [399] applied to [1264].
[1307] [720] applied to [1042].
[1308] [253] applied to [1307].
[1309] [1308] applied to [1086].
[1310] [1306] applied to [1309].
[1311] [726] applied to [1042].
[1312] [1310] applied to [1311].
[1313] [1305] applied to [1312].
[1314] [1271] applied to [1313].
[1315] [470] applied to [1155].
[1316] [1315] applied to [1143].
[1317] [1158] applied to [91].
[1318] [1317] applied to [1134].
[1319] [1318] applied to [1164].
[1320] [1319] applied to [1195].
[1321] [1316] applied to [1320].
[1322] [1321] applied to [1177].
[1323] [1314] applied to [1322].
[1324] [1268] applied to [1323].
[1325] [399] applied to [1260].
[1326] [816] applied to [1042].
[1327] [246] applied to [1326].
[1328] [1327] applied to [1184].
[1329] [1325] applied to [1328].
[1330] [823] applied to [288].
[1331] [1330] applied to [1042].
[1332] [1329] applied to [1331].
[1333] [1324] applied to [1332].
[1334] [1263] applied to [1333].
[1335] [1257] applied to [1334].
[1336] [1255] applied to [1335].
[1337] [1253] applied to [1336].
[1338] [532] applied to [217].
[1339] [1338] applied to [1042].
[1340] [538] applied to [639].
[1341] [272] applied to [1340].
[1342] [1341] applied to [1042].
[1343] [537] applied to [1342].
[1344] [1343] applied to [293].
[1345] [1344] applied to [569].
[1346] [246] applied to [1153].
[1347] [1346] applied to [1272].
[1348] [571] applied to [1347].
[1349] [1348] applied to [1342].
[1350] [576] applied to [1153].
[1351] [1350] applied to [264].
[1352] [1351] applied to [1272].
[1353] [1352] applied to [1164].
[1354] [1353] applied to [1302].
[1355] [1349] applied to [1354].
[1356] [399] applied to [1342].
[1357] [246] applied to [1172].
[1358] [1357] applied to [1307].
[1359] [1356] applied to [1358].
[1360] [587] applied to [639].
[1361] [1360] applied to [1042].
[1362] [1359] applied to [1361].
[1363] [1355] applied to [1362].
[1364] [1345] applied to [1363].
[1365] [1339] applied to [1364].
[1366] [1337] applied to [1365].
[1367] [1251] applied to [1366].
[1368] [1055] applied to [1367].
[1369] [1049] applied to [1368].
[1370] [227] applied to [200].
[1371] [1370] applied to [1042].
[1372] [232] applied to [200].
[1373] [1372] applied to [1042].
[1374] [246] applied to [893].
[1375] [253] applied to [889].
[1376] [1375] applied to [91].
[1377] [1374] applied to [1376].
[1378] [237] applied to [1377].
[1379] [282] applied to [213].
[1380] [280] applied to [1379].
[1381] [286] applied to [217].
[1382] [1380] applied to [1381].
[1383] [272] applied to [1382].
[1384] [1383] applied to [1042].
[1385] [1378] applied to [1384].
[1386] [1385] applied to [293].
[1387] [295] applied to [893].
[1388] [1387] applied to [1376].
[1389] [298] applied to [889].
[1390] [1389] applied to [893].
[1391] [910] applied to [888].
[1392] [1391] applied to [892].
[1393] [1392] applied to [23].
[1394] [1390] applied to [1393].
[1395] [1388] applied to [1394].
[1396] [1386] applied to [1395].
[1397] [326] applied to [1377].
[1398] [246] applied to [1226].
[1399] [335] applied to [217].
[1400] [334] applied to [1399].
[1401] [1400] applied to [345].
[1402] [272] applied to [1401].
[1403] [1402] applied to [1042].
[1404] [1398] applied to [1403].
[1405] [1397] applied to [1404].
[1406] [1405] applied to [1384].
[1407] [352] applied to [893].
[1408] [1407] applied to [1226].
[1409] [1408] applied to [1376].
[1410] [1409] applied to [1403].
[1411] [971] applied to [1226].
[1412] [1411] applied to [974].
[1413] [978] applied to [1226].
[1414] [1413] applied to [981].
[1415] [1414] applied to [1247].
[1416] [1412] applied to [1415].
[1417] [1410] applied to [1416].
[1418] [326] applied to [1376].
[1419] [253] applied to [1342].
[1420] [1419] applied to [1134].
[1421] [1418] applied to [1420].
[1422] [1421] applied to [1403].
[1423] [371] applied to [889].
[1424] [1423] applied to [1342].
[1425] [1424] applied to [91].
[1426] [1425] applied to [1134].
[1427] [942] applied to [1342].
[1428] [1427] applied to [946].
[1429] [950] applied to [1342].
[1430] [1429] applied to [954].
[1431] [1430] applied to [1363].
[1432] [1428] applied to [1431].
[1433] [1426] applied to [1432].
[1434] [1433] applied to [1195].
[1435] [1422] applied to [1434].
[1436] [399] applied to [1403].
[1437] [272] applied to [1399].
[1438] [1437] applied to [1042].
[1439] [253] applied to [1438].
[1440] [1439] applied to [1134].
[1441] [1436] applied to [1440].
[1442] [463] applied to [1399].
[1443] [1442] applied to [345].
[1444] [1443] applied to [1042].
[1445] [1441] applied to [1444].
[1446] [1435] applied to [1445].
[1447] [1417] applied to [1446].
[1448] [1406] applied to [1447].
[1449] [399] applied to [1384].
[1450] [272] applied to [1379].
[1451] [1450] applied to [1042].
[1452] [246] applied to [1451].
[1453] [272] applied to [1381].
[1454] [1453] applied to [1042].
[1455] [1452] applied to [1454].
[1456] [1449] applied to [1455].
[1457] [522] applied to [1379].
[1458] [1457] applied to [1381].
[1459] [1458] applied to [1042].
[1460] [1456] applied to [1459].
[1461] [1448] applied to [1460].
[1462] [1396] applied to [1461].
[1463] [1373] applied to [1462].
[1464] [1371] applied to [1463].
[1465] [1369] applied to [1464].
[1466] [1043] applied to [1465].
[1467] the function of one explicit argument "h₂" of type [70], returning [1466].
[1468] [1020] applied to [1467].
[1469] the function of one explicit argument "a._@._internal.0.Features.202176086._hygCtx._hyg.47" of type [45], returning [1468].
[1470] the function of one explicit argument "n" of type [1], returning [1469].
The value (proof or definition) of Z2.flip_flip._proof_1_1 is [1470].
```

## Declaration `instDecidableEqPt.decEq._proof_3`

Axioms used: none.

```text
[1] the constant Int.
[2] the constant Not.
[3] the constant Eq at universe levels (1).
[4] [3] applied to [1].
[5] the variable bound 3 binders out (0 = nearest).
[6] [4] applied to [5].
[7] the variable bound 1 binders out (0 = nearest).
[8] [6] applied to [7].
[9] [2] applied to [8].
[10] the constant Pt.
[11] [3] applied to [10].
[12] the constant Pt.mk.
[13] the variable bound 4 binders out (0 = nearest).
[14] [12] applied to [13].
[15] [14] applied to [5].
[16] [11] applied to [15].
[17] the variable bound 2 binders out (0 = nearest).
[18] [12] applied to [17].
[19] [18] applied to [7].
[20] [16] applied to [19].
[21] the constant False.
[22] for every explicit argument "n._@.Features.3744111921._hygCtx._hyg.18" of type [20], the type [21].
[23] for every explicit argument "h._@.Features.3744111921._hygCtx._hyg.18" of type [9], the type [22].
[24] for every explicit argument "b._@.Features.3744111921._hygCtx._hyg.17" of type [1], the type [23].
[25] for every explicit argument "b._@.Features.3744111921._hygCtx._hyg.15" of type [1], the type [24].
[26] for every explicit argument "a._@.Features.3744111921._hygCtx._hyg.16" of type [1], the type [25].
[27] for every explicit argument "a._@.Features.3744111921._hygCtx._hyg.14" of type [1], the type [26].
The type (statement) of instDecidableEqPt.decEq._proof_3 is [27].
[28] the constant Pt.mk.noConfusion at universe levels (0).
[29] [28] applied to [21].
[30] the variable bound 5 binders out (0 = nearest).
[31] [29] applied to [30].
[32] [31] applied to [13].
[33] [32] applied to [5].
[34] [33] applied to [17].
[35] the variable bound 0 binders out (0 = nearest).
[36] [34] applied to [35].
[37] [4] applied to [30].
[38] [37] applied to [5].
[39] [5] applied to [7].
[40] the function of one explicit argument "y_eq._@.Features.18944134._hygCtx._hyg.124" of type [38], returning [39].
[41] the function of one explicit argument "x_eq._@.Features.18944134._hygCtx._hyg.123" of type [38], returning [40].
[42] [36] applied to [41].
[43] the function of one explicit argument "n._@.Features.3744111921._hygCtx._hyg.18" of type [20], returning [42].
[44] the function of one explicit argument "h._@.Features.3744111921._hygCtx._hyg.18" of type [9], returning [43].
[45] the function of one explicit argument "b._@.Features.3744111921._hygCtx._hyg.17" of type [1], returning [44].
[46] the function of one explicit argument "b._@.Features.3744111921._hygCtx._hyg.15" of type [1], returning [45].
[47] the function of one explicit argument "a._@.Features.3744111921._hygCtx._hyg.16" of type [1], returning [46].
[48] the function of one explicit argument "a._@.Features.3744111921._hygCtx._hyg.14" of type [1], returning [47].
The value (proof or definition) of instDecidableEqPt.decEq._proof_3 is [48].
```

## Declaration `instDecidableEqPt.decEq._proof_2`

Axioms used: none.

```text
[1] the constant Int.
[2] the constant Not.
[3] the constant Eq at universe levels (1).
[4] [3] applied to [1].
[5] the variable bound 1 binders out (0 = nearest).
[6] [4] applied to [5].
[7] the variable bound 0 binders out (0 = nearest).
[8] [6] applied to [7].
[9] [2] applied to [8].
[10] the constant Pt.
[11] [3] applied to [10].
[12] the constant Pt.mk.
[13] the variable bound 3 binders out (0 = nearest).
[14] [12] applied to [13].
[15] the variable bound 2 binders out (0 = nearest).
[16] [14] applied to [15].
[17] [11] applied to [16].
[18] [14] applied to [5].
[19] [17] applied to [18].
[20] the constant False.
[21] for every explicit argument "n._@.Features.3744111921._hygCtx._hyg.19" of type [19], the type [20].
[22] for every explicit argument "h._@.Features.3744111921._hygCtx._hyg.19" of type [9], the type [21].
[23] for every explicit argument "b._@.Features.3744111921._hygCtx._hyg.17" of type [1], the type [22].
[24] for every explicit argument "a._@.Features.3744111921._hygCtx._hyg.16" of type [1], the type [23].
[25] for every explicit argument "a._@.Features.3744111921._hygCtx._hyg.14" of type [1], the type [24].
The type (statement) of instDecidableEqPt.decEq._proof_2 is [25].
[26] the constant Pt.mk.noConfusion at universe levels (0).
[27] [26] applied to [20].
[28] the variable bound 4 binders out (0 = nearest).
[29] [27] applied to [28].
[30] [29] applied to [13].
[31] [30] applied to [28].
[32] [31] applied to [15].
[33] [32] applied to [7].
[34] [4] applied to [28].
[35] [34] applied to [28].
[36] [34] applied to [13].
[37] [13] applied to [7].
[38] the function of one explicit argument "y_eq._@.Features.18944134._hygCtx._hyg.113" of type [36], returning [37].
[39] the function of one explicit argument "x_eq._@.Features.18944134._hygCtx._hyg.112" of type [35], returning [38].
[40] [33] applied to [39].
[41] the function of one explicit argument "n._@.Features.3744111921._hygCtx._hyg.19" of type [19], returning [40].
[42] the function of one explicit argument "h._@.Features.3744111921._hygCtx._hyg.19" of type [9], returning [41].
[43] the function of one explicit argument "b._@.Features.3744111921._hygCtx._hyg.17" of type [1], returning [42].
[44] the function of one explicit argument "a._@.Features.3744111921._hygCtx._hyg.16" of type [1], returning [43].
[45] the function of one explicit argument "a._@.Features.3744111921._hygCtx._hyg.14" of type [1], returning [44].
The value (proof or definition) of instDecidableEqPt.decEq._proof_2 is [45].
```

## Declaration `instDecidableEqPt.decEq._proof_1`

Axioms used: none.

```text
[1] the constant Int.
[2] the constant Eq at universe levels (1).
[3] the constant Pt.
[4] [2] applied to [3].
[5] the constant Pt.mk.
[6] the variable bound 1 binders out (0 = nearest).
[7] [5] applied to [6].
[8] the variable bound 0 binders out (0 = nearest).
[9] [7] applied to [8].
[10] [4] applied to [9].
[11] [10] applied to [9].
[12] for every explicit argument "a._@.Features.3744111921._hygCtx._hyg.16" of type [1], the type [11].
[13] for every explicit argument "a._@.Features.3744111921._hygCtx._hyg.14" of type [1], the type [12].
The type (statement) of instDecidableEqPt.decEq._proof_1 is [13].
[14] the constant rfl at universe levels (1).
[15] [14] applied to [3].
[16] [15] applied to [9].
[17] the function of one explicit argument "a._@.Features.3744111921._hygCtx._hyg.16" of type [1], returning [16].
[18] the function of one explicit argument "a._@.Features.3744111921._hygCtx._hyg.14" of type [1], returning [17].
The value (proof or definition) of instDecidableEqPt.decEq._proof_1 is [18].
```

## Declaration `instDecidableEqPt.decEq.match_1`

Axioms used: none.

Universe parameters: u_1.

```text
[1] the constant Pt.
[2] the universe Sort u_1.
[3] for every explicit argument "x._@.Features.3744111921._hygCtx.13.Features.18944134._hygCtx._hyg.18" of type [1], the type [2].
[4] for every explicit argument "x._@.Features.3744111921._hygCtx.12.Features.18944134._hygCtx._hyg.16" of type [1], the type [3].
[5] the constant Int.
[6] the variable bound 6 binders out (0 = nearest).
[7] the constant Pt.mk.
[8] the variable bound 3 binders out (0 = nearest).
[9] [7] applied to [8].
[10] the variable bound 2 binders out (0 = nearest).
[11] [9] applied to [10].
[12] [6] applied to [11].
[13] the variable bound 1 binders out (0 = nearest).
[14] [7] applied to [13].
[15] the variable bound 0 binders out (0 = nearest).
[16] [14] applied to [15].
[17] [12] applied to [16].
[18] for every explicit argument "b._@.Features.3744111921._hygCtx._hyg.17" of type [5], the type [17].
[19] for every explicit argument "b._@.Features.3744111921._hygCtx._hyg.15" of type [5], the type [18].
[20] for every explicit argument "a._@.Features.3744111921._hygCtx._hyg.16" of type [5], the type [19].
[21] for every explicit argument "a._@.Features.3744111921._hygCtx._hyg.14" of type [5], the type [20].
[22] [8] applied to [10].
[23] [22] applied to [13].
[24] for every explicit argument "h_1" of type [21], the type [23].
[25] for every explicit argument "x._@.Features.3744111921._hygCtx.13.Features.18944134._hygCtx._hyg.18" of type [1], the type [24].
[26] for every explicit argument "x._@.Features.3744111921._hygCtx.12.Features.18944134._hygCtx._hyg.16" of type [1], the type [25].
[27] for every explicit argument "motive" of type [4], the type [26].
The type (statement) of instDecidableEqPt.decEq.match_1 is [27].
[28] the constant Pt.casesOn at universe levels (u_1).
[29] the variable bound 4 binders out (0 = nearest).
[30] [29] applied to [15].
[31] [30] applied to [10].
[32] the function of one explicit argument "x" of type [1], returning [31].
[33] [28] applied to [32].
[34] [33] applied to [10].
[35] [7] applied to [10].
[36] [35] applied to [13].
[37] [6] applied to [36].
[38] [37] applied to [15].
[39] the function of one explicit argument "x" of type [1], returning [38].
[40] [28] applied to [39].
[41] [40] applied to [8].
[42] [29] applied to [8].
[43] [42] applied to [10].
[44] [43] applied to [13].
[45] [44] applied to [15].
[46] the function of one explicit argument "y._@.Features.18944134._hygCtx._hyg.66" of type [5], returning [45].
[47] the function of one explicit argument "x._@.Features.18944134._hygCtx._hyg.65" of type [5], returning [46].
[48] [41] applied to [47].
[49] the function of one explicit argument "y._@.Features.18944134._hygCtx._hyg.64" of type [5], returning [48].
[50] the function of one explicit argument "x._@.Features.18944134._hygCtx._hyg.63" of type [5], returning [49].
[51] [34] applied to [50].
[52] the function of one explicit argument "h_1" of type [21], returning [51].
[53] the function of one explicit argument "x._@.Features.3744111921._hygCtx.13.Features.18944134._hygCtx._hyg.18" of type [1], returning [52].
[54] the function of one explicit argument "x._@.Features.3744111921._hygCtx.12.Features.18944134._hygCtx._hyg.16" of type [1], returning [53].
[55] the function of one explicit argument "motive" of type [4], returning [54].
The value (proof or definition) of instDecidableEqPt.decEq.match_1 is [55].
```

## Declaration `unicode_names._proof_1_1`

Axioms used: Quot.sound, propext.

```text
[1] the constant Nat.
[2] the constant Not.
[3] the constant Eq at universe levels (1).
[4] [3] applied to [1].
[5] the constant HAdd.hAdd at universe levels (0, 0, 0).
[6] [5] applied to [1].
[7] [6] applied to [1].
[8] [7] applied to [1].
[9] the constant instHAdd at universe levels (0).
[10] [9] applied to [1].
[11] the constant instAddNat.
[12] [10] applied to [11].
[13] [8] applied to [12].
[14] the variable bound 2 binders out (0 = nearest).
[15] [13] applied to [14].
[16] the variable bound 1 binders out (0 = nearest).
[17] [15] applied to [16].
[18] [13] applied to [17].
[19] the variable bound 0 binders out (0 = nearest).
[20] [18] applied to [19].
[21] [4] applied to [20].
[22] [13] applied to [19].
[23] [22] applied to [16].
[24] [13] applied to [23].
[25] [24] applied to [14].
[26] [21] applied to [25].
[27] [2] applied to [26].
[28] the constant False.
[29] for every explicit argument "a._@._internal.0.Features.669139743._hygCtx._hyg.22" of type [27], the type [28].
[30] for every explicit argument "ℓ'" of type [1], the type [29].
[31] for every explicit argument "«weird name»" of type [1], the type [30].
[32] for every explicit argument "α₁" of type [1], the type [31].
The type (statement) of unicode_names._proof_1_1 is [32].
[33] the constant Or.elim.
[34] the constant LT.lt at universe levels (0).
[35] [34] applied to [1].
[36] the constant instLTNat.
[37] [35] applied to [36].
[38] the variable bound 3 binders out (0 = nearest).
[39] [13] applied to [38].
[40] [39] applied to [14].
[41] [13] applied to [40].
[42] [41] applied to [16].
[43] [37] applied to [42].
[44] [13] applied to [16].
[45] [44] applied to [14].
[46] [13] applied to [45].
[47] [46] applied to [38].
[48] [43] applied to [47].
[49] [33] applied to [48].
[50] the constant GT.gt at universe levels (0).
[51] [50] applied to [1].
[52] [51] applied to [36].
[53] [52] applied to [42].
[54] [53] applied to [47].
[55] [49] applied to [54].
[56] [55] applied to [28].
[57] the constant Nat.lt_or_gt_of_ne.
[58] [57] applied to [42].
[59] [58] applied to [47].
[60] [59] applied to [19].
[61] [56] applied to [60].
[62] the constant Lean.Omega.Constraint.not_sat'_of_isImpossible.
[63] the constant Lean.Omega.Constraint.mk.
[64] the constant Option.some at universe levels (0).
[65] the constant Int.
[66] [64] applied to [65].
[67] the constant OfNat.ofNat at universe levels (0).
[68] [67] applied to [65].
[69] the natural number literal 1.
[70] [68] applied to [69].
[71] the constant instOfNat.
[72] [71] applied to [69].
[73] [70] applied to [72].
[74] [66] applied to [73].
[75] [63] applied to [74].
[76] the natural number literal 0.
[77] [68] applied to [76].
[78] [71] applied to [76].
[79] [77] applied to [78].
[80] [66] applied to [79].
[81] [75] applied to [80].
[82] [62] applied to [81].
[83] the constant of_decide_eq_true.
[84] the constant Bool.
[85] [3] applied to [84].
[86] the constant Lean.Omega.Constraint.isImpossible.
[87] [86] applied to [81].
[88] [85] applied to [87].
[89] the constant Bool.true.
[90] [88] applied to [89].
[91] [83] applied to [90].
[92] the constant instDecidableEqBool.
[93] [92] applied to [87].
[94] [93] applied to [89].
[95] [91] applied to [94].
[96] the constant id at universe levels (0).
[97] the constant Decidable.decide.
[98] [97] applied to [90].
[99] [98] applied to [94].
[100] [85] applied to [99].
[101] [100] applied to [89].
[102] [96] applied to [101].
[103] the constant Eq.refl at universe levels (1).
[104] [103] applied to [84].
[105] [104] applied to [89].
[106] [102] applied to [105].
[107] [95] applied to [106].
[108] [82] applied to [107].
[109] the constant List.cons at universe levels (0).
[110] [109] applied to [65].
[111] [110] applied to [79].
[112] the constant List.nil at universe levels (0).
[113] [112] applied to [65].
[114] [111] applied to [113].
[115] [111] applied to [114].
[116] [111] applied to [115].
[117] [108] applied to [116].
[118] the constant Lean.Omega.Coeffs.ofList.
[119] the constant Nat.cast at universe levels (0).
[120] [119] applied to [65].
[121] the constant instNatCastInt.
[122] [120] applied to [121].
[123] [122] applied to [14].
[124] [110] applied to [123].
[125] [122] applied to [38].
[126] [110] applied to [125].
[127] the variable bound 4 binders out (0 = nearest).
[128] [122] applied to [127].
[129] [110] applied to [128].
[130] [129] applied to [113].
[131] [126] applied to [130].
[132] [124] applied to [131].
[133] [118] applied to [132].
[134] [117] applied to [133].
[135] the constant Lean.Omega.tidy_sat.
[136] the constant Option.none at universe levels (0).
[137] [136] applied to [65].
[138] [75] applied to [137].
[139] [135] applied to [138].
[140] [139] applied to [116].
[141] [140] applied to [133].
[142] the constant Lean.Omega.Constraint.addInequality_sat.
[143] the constant Neg.neg at universe levels (0).
[144] [143] applied to [65].
[145] the constant Int.instNegInt.
[146] [144] applied to [145].
[147] [146] applied to [73].
[148] [142] applied to [147].
[149] [148] applied to [116].
[150] [149] applied to [133].
[151] the constant le_of_le_of_eq at universe levels (0).
[152] [151] applied to [65].
[153] [152] applied to [79].
[154] the constant HSub.hSub at universe levels (0, 0, 0).
[155] [154] applied to [65].
[156] [155] applied to [65].
[157] [156] applied to [65].
[158] the constant instHSub at universe levels (0).
[159] [158] applied to [65].
[160] the constant Int.instSub.
[161] [159] applied to [160].
[162] [157] applied to [161].
[163] [15] applied to [38].
[164] [13] applied to [163].
[165] [164] applied to [127].
[166] [122] applied to [165].
[167] [162] applied to [166].
[168] [5] applied to [65].
[169] [168] applied to [65].
[170] [169] applied to [65].
[171] [9] applied to [65].
[172] the constant Int.instAdd.
[173] [171] applied to [172].
[174] [170] applied to [173].
[175] [13] applied to [127].
[176] [175] applied to [38].
[177] [13] applied to [176].
[178] [177] applied to [14].
[179] [122] applied to [178].
[180] [174] applied to [179].
[181] [180] applied to [73].
[182] [167] applied to [181].
[183] [153] applied to [182].
[184] the constant Lean.Omega.LinearCombo.eval.
[185] the constant Lean.Omega.LinearCombo.
[186] [154] applied to [185].
[187] [186] applied to [185].
[188] [187] applied to [185].
[189] [158] applied to [185].
[190] the constant Lean.Omega.LinearCombo.instSub.
[191] [189] applied to [190].
[192] [188] applied to [191].
[193] the constant Lean.Omega.LinearCombo.mk.
[194] [193] applied to [79].
[195] [110] applied to [73].
[196] [195] applied to [113].
[197] [195] applied to [196].
[198] [195] applied to [197].
[199] [194] applied to [198].
[200] [192] applied to [199].
[201] [193] applied to [73].
[202] [201] applied to [198].
[203] [200] applied to [202].
[204] [184] applied to [203].
[205] [204] applied to [133].
[206] [183] applied to [205].
[207] the constant Int.instLEInt.
[208] [206] applied to [207].
[209] the constant Int.sub_nonneg_of_le.
[210] [209] applied to [166].
[211] [210] applied to [181].
[212] the constant Int.add_one_le_of_lt.
[213] [212] applied to [179].
[214] [213] applied to [166].
[215] the constant Lean.Omega.Int.ofNat_lt_of_lt.
[216] [215] applied to [178].
[217] [216] applied to [165].
[218] [217] applied to [19].
[219] [214] applied to [218].
[220] [211] applied to [219].
[221] [208] applied to [220].
[222] the constant Eq.trans at universe levels (1).
[223] [222] applied to [65].
[224] [223] applied to [182].
[225] [5] applied to [185].
[226] [225] applied to [185].
[227] [226] applied to [185].
[228] [9] applied to [185].
[229] the constant Lean.Omega.LinearCombo.instAdd.
[230] [228] applied to [229].
[231] [227] applied to [230].
[232] [194] applied to [197].
[233] [231] applied to [232].
[234] [111] applied to [196].
[235] [111] applied to [234].
[236] [194] applied to [235].
[237] [233] applied to [236].
[238] [184] applied to [237].
[239] [238] applied to [133].
[240] [162] applied to [239].
[241] [231] applied to [199].
[242] [201] applied to [113].
[243] [241] applied to [242].
[244] [184] applied to [243].
[245] [244] applied to [133].
[246] [240] applied to [245].
[247] [224] applied to [246].
[248] [247] applied to [205].
[249] the constant Lean.Omega.Int.sub_congr.
[250] [249] applied to [166].
[251] [250] applied to [239].
[252] [251] applied to [181].
[253] [252] applied to [245].
[254] [223] applied to [166].
[255] [122] applied to [163].
[256] [174] applied to [255].
[257] [256] applied to [128].
[258] [254] applied to [257].
[259] [258] applied to [239].
[260] the constant Int.natCast_add.
[261] [260] applied to [163].
[262] [261] applied to [127].
[263] [259] applied to [262].
[264] [223] applied to [257].
[265] [194] applied to [196].
[266] [231] applied to [265].
[267] [194] applied to [234].
[268] [266] applied to [267].
[269] [184] applied to [268].
[270] [269] applied to [133].
[271] [174] applied to [270].
[272] the constant Lean.Omega.LinearCombo.coordinate.
[273] [67] applied to [1].
[274] the natural number literal 2.
[275] [273] applied to [274].
[276] the constant instOfNatNat.
[277] [276] applied to [274].
[278] [275] applied to [277].
[279] [272] applied to [278].
[280] [184] applied to [279].
[281] [280] applied to [133].
[282] [271] applied to [281].
[283] [264] applied to [282].
[284] [283] applied to [239].
[285] the constant Lean.Omega.Int.add_congr.
[286] [285] applied to [255].
[287] [286] applied to [270].
[288] [287] applied to [128].
[289] [288] applied to [281].
[290] [223] applied to [255].
[291] [174] applied to [123].
[292] [291] applied to [125].
[293] [290] applied to [292].
[294] [293] applied to [270].
[295] [260] applied to [14].
[296] [295] applied to [38].
[297] [294] applied to [296].
[298] [223] applied to [292].
[299] [273] applied to [76].
[300] [276] applied to [76].
[301] [299] applied to [300].
[302] [272] applied to [301].
[303] [184] applied to [302].
[304] [303] applied to [133].
[305] [174] applied to [304].
[306] [273] applied to [69].
[307] [276] applied to [69].
[308] [306] applied to [307].
[309] [272] applied to [308].
[310] [184] applied to [309].
[311] [310] applied to [133].
[312] [305] applied to [311].
[313] [298] applied to [312].
[314] [313] applied to [270].
[315] [285] applied to [123].
[316] [315] applied to [304].
[317] [316] applied to [125].
[318] [317] applied to [311].
[319] the constant Eq.symm at universe levels (1).
[320] [319] applied to [65].
[321] [320] applied to [304].
[322] [321] applied to [123].
[323] the constant Lean.Omega.LinearCombo.coordinate_eval_0.
[324] [323] applied to [123].
[325] [324] applied to [131].
[326] [322] applied to [325].
[327] [318] applied to [326].
[328] [320] applied to [311].
[329] [328] applied to [125].
[330] the constant Lean.Omega.LinearCombo.coordinate_eval_1.
[331] [330] applied to [123].
[332] [331] applied to [125].
[333] [332] applied to [130].
[334] [329] applied to [333].
[335] [327] applied to [334].
[336] [314] applied to [335].
[337] [320] applied to [270].
[338] [184] applied to [265].
[339] [338] applied to [133].
[340] [174] applied to [339].
[341] [184] applied to [267].
[342] [341] applied to [133].
[343] [340] applied to [342].
[344] [337] applied to [343].
[345] the constant Lean.Omega.LinearCombo.add_eval.
[346] [345] applied to [265].
[347] [346] applied to [267].
[348] [347] applied to [133].
[349] [344] applied to [348].
[350] [336] applied to [349].
[351] [297] applied to [350].
[352] [289] applied to [351].
[353] [320] applied to [281].
[354] [353] applied to [128].
[355] the constant Lean.Omega.LinearCombo.coordinate_eval_2.
[356] [355] applied to [123].
[357] [356] applied to [125].
[358] [357] applied to [128].
[359] [358] applied to [113].
[360] [354] applied to [359].
[361] [352] applied to [360].
[362] [284] applied to [361].
[363] [320] applied to [239].
[364] [184] applied to [232].
[365] [364] applied to [133].
[366] [174] applied to [365].
[367] [184] applied to [236].
[368] [367] applied to [133].
[369] [366] applied to [368].
[370] [363] applied to [369].
[371] [345] applied to [232].
[372] [371] applied to [236].
[373] [372] applied to [133].
[374] [370] applied to [373].
[375] [362] applied to [374].
[376] [263] applied to [375].
[377] [253] applied to [376].
[378] [223] applied to [181].
[379] [111] applied to [197].
[380] [194] applied to [379].
[381] [231] applied to [380].
[382] [381] applied to [265].
[383] [184] applied to [382].
[384] [383] applied to [133].
[385] [174] applied to [384].
[386] [184] applied to [242].
[387] [386] applied to [133].
[388] [385] applied to [387].
[389] [378] applied to [388].
[390] [389] applied to [245].
[391] [285] applied to [179].
[392] [391] applied to [384].
[393] [392] applied to [73].
[394] [393] applied to [387].
[395] [223] applied to [179].
[396] [122] applied to [176].
[397] [174] applied to [396].
[398] [397] applied to [123].
[399] [395] applied to [398].
[400] [399] applied to [384].
[401] [260] applied to [176].
[402] [401] applied to [14].
[403] [400] applied to [402].
[404] [223] applied to [398].
[405] [231] applied to [236].
[406] [405] applied to [267].
[407] [184] applied to [406].
[408] [407] applied to [133].
[409] [174] applied to [408].
[410] [409] applied to [304].
[411] [404] applied to [410].
[412] [411] applied to [384].
[413] [285] applied to [396].
[414] [413] applied to [408].
[415] [414] applied to [123].
[416] [415] applied to [304].
[417] [223] applied to [396].
[418] [174] applied to [128].
[419] [418] applied to [125].
[420] [417] applied to [419].
[421] [420] applied to [408].
[422] [260] applied to [127].
[423] [422] applied to [38].
[424] [421] applied to [423].
[425] [223] applied to [419].
[426] [174] applied to [281].
[427] [426] applied to [311].
[428] [425] applied to [427].
[429] [428] applied to [408].
[430] [285] applied to [128].
[431] [430] applied to [281].
[432] [431] applied to [125].
[433] [432] applied to [311].
[434] [433] applied to [360].
[435] [434] applied to [334].
[436] [429] applied to [435].
[437] [320] applied to [408].
[438] [174] applied to [368].
[439] [438] applied to [342].
[440] [437] applied to [439].
[441] [345] applied to [236].
[442] [441] applied to [267].
[443] [442] applied to [133].
[444] [440] applied to [443].
[445] [436] applied to [444].
[446] [424] applied to [445].
[447] [416] applied to [446].
[448] [447] applied to [326].
[449] [412] applied to [448].
[450] [320] applied to [384].
[451] [184] applied to [380].
[452] [451] applied to [133].
[453] [174] applied to [452].
[454] [453] applied to [339].
[455] [450] applied to [454].
[456] [345] applied to [380].
[457] [456] applied to [265].
[458] [457] applied to [133].
[459] [455] applied to [458].
[460] [449] applied to [459].
[461] [403] applied to [460].
[462] [394] applied to [461].
[463] [3] applied to [65].
[464] [463] applied to [73].
[465] [464] applied to [387].
[466] [96] applied to [465].
[467] [103] applied to [65].
[468] [467] applied to [73].
[469] [466] applied to [468].
[470] [462] applied to [469].
[471] [390] applied to [470].
[472] [320] applied to [245].
[473] [184] applied to [199].
[474] [473] applied to [133].
[475] [174] applied to [474].
[476] [475] applied to [387].
[477] [472] applied to [476].
[478] [345] applied to [199].
[479] [478] applied to [242].
[480] [479] applied to [133].
[481] [477] applied to [480].
[482] [471] applied to [481].
[483] [377] applied to [482].
[484] [248] applied to [483].
[485] [320] applied to [205].
[486] [162] applied to [474].
[487] [184] applied to [202].
[488] [487] applied to [133].
[489] [486] applied to [488].
[490] [485] applied to [489].
[491] the constant Lean.Omega.LinearCombo.sub_eval.
[492] [491] applied to [199].
[493] [492] applied to [202].
[494] [493] applied to [133].
[495] [490] applied to [494].
[496] [484] applied to [495].
[497] [221] applied to [496].
[498] [150] applied to [497].
[499] [141] applied to [498].
[500] [134] applied to [499].
[501] the function of one explicit argument "h₁" of type [48], returning [500].
[502] [61] applied to [501].
[503] [124] applied to [113].
[504] [126] applied to [503].
[505] [129] applied to [504].
[506] [118] applied to [505].
[507] [117] applied to [506].
[508] [140] applied to [506].
[509] [149] applied to [506].
[510] [162] applied to [179].
[511] [174] applied to [166].
[512] [511] applied to [73].
[513] [510] applied to [512].
[514] [153] applied to [513].
[515] [204] applied to [506].
[516] [514] applied to [515].
[517] [516] applied to [207].
[518] [209] applied to [179].
[519] [518] applied to [512].
[520] [212] applied to [166].
[521] [520] applied to [179].
[522] [215] applied to [165].
[523] [522] applied to [178].
[524] [523] applied to [19].
[525] [521] applied to [524].
[526] [519] applied to [525].
[527] [517] applied to [526].
[528] [223] applied to [513].
[529] [238] applied to [506].
[530] [162] applied to [529].
[531] [244] applied to [506].
[532] [530] applied to [531].
[533] [528] applied to [532].
[534] [533] applied to [515].
[535] [249] applied to [179].
[536] [535] applied to [529].
[537] [536] applied to [512].
[538] [537] applied to [531].
[539] [399] applied to [529].
[540] [539] applied to [402].
[541] [269] applied to [506].
[542] [174] applied to [541].
[543] [280] applied to [506].
[544] [542] applied to [543].
[545] [404] applied to [544].
[546] [545] applied to [529].
[547] [413] applied to [541].
[548] [547] applied to [123].
[549] [548] applied to [543].
[550] [420] applied to [541].
[551] [550] applied to [423].
[552] [303] applied to [506].
[553] [174] applied to [552].
[554] [310] applied to [506].
[555] [553] applied to [554].
[556] [425] applied to [555].
[557] [556] applied to [541].
[558] [430] applied to [552].
[559] [558] applied to [125].
[560] [559] applied to [554].
[561] [320] applied to [552].
[562] [561] applied to [128].
[563] [323] applied to [128].
[564] [563] applied to [504].
[565] [562] applied to [564].
[566] [560] applied to [565].
[567] [320] applied to [554].
[568] [567] applied to [125].
[569] [330] applied to [128].
[570] [569] applied to [125].
[571] [570] applied to [503].
[572] [568] applied to [571].
[573] [566] applied to [572].
[574] [557] applied to [573].
[575] [320] applied to [541].
[576] [338] applied to [506].
[577] [174] applied to [576].
[578] [341] applied to [506].
[579] [577] applied to [578].
[580] [575] applied to [579].
[581] [347] applied to [506].
[582] [580] applied to [581].
[583] [574] applied to [582].
[584] [551] applied to [583].
[585] [549] applied to [584].
[586] [320] applied to [543].
[587] [586] applied to [123].
[588] [355] applied to [128].
[589] [588] applied to [125].
[590] [589] applied to [123].
[591] [590] applied to [113].
[592] [587] applied to [591].
[593] [585] applied to [592].
[594] [546] applied to [593].
[595] [320] applied to [529].
[596] [364] applied to [506].
[597] [174] applied to [596].
[598] [367] applied to [506].
[599] [597] applied to [598].
[600] [595] applied to [599].
[601] [372] applied to [506].
[602] [600] applied to [601].
[603] [594] applied to [602].
[604] [540] applied to [603].
[605] [538] applied to [604].
[606] [223] applied to [512].
[607] [383] applied to [506].
[608] [174] applied to [607].
[609] [386] applied to [506].
[610] [608] applied to [609].
[611] [606] applied to [610].
[612] [611] applied to [531].
[613] [285] applied to [166].
[614] [613] applied to [607].
[615] [614] applied to [73].
[616] [615] applied to [609].
[617] [258] applied to [607].
[618] [617] applied to [262].
[619] [407] applied to [506].
[620] [174] applied to [619].
[621] [620] applied to [552].
[622] [264] applied to [621].
[623] [622] applied to [607].
[624] [286] applied to [619].
[625] [624] applied to [128].
[626] [625] applied to [552].
[627] [293] applied to [619].
[628] [627] applied to [296].
[629] [174] applied to [543].
[630] [629] applied to [554].
[631] [298] applied to [630].
[632] [631] applied to [619].
[633] [315] applied to [543].
[634] [633] applied to [125].
[635] [634] applied to [554].
[636] [635] applied to [592].
[637] [636] applied to [572].
[638] [632] applied to [637].
[639] [320] applied to [619].
[640] [174] applied to [598].
[641] [640] applied to [578].
[642] [639] applied to [641].
[643] [442] applied to [506].
[644] [642] applied to [643].
[645] [638] applied to [644].
[646] [628] applied to [645].
[647] [626] applied to [646].
[648] [647] applied to [565].
[649] [623] applied to [648].
[650] [320] applied to [607].
[651] [451] applied to [506].
[652] [174] applied to [651].
[653] [652] applied to [576].
[654] [650] applied to [653].
[655] [457] applied to [506].
[656] [654] applied to [655].
[657] [649] applied to [656].
[658] [618] applied to [657].
[659] [616] applied to [658].
[660] [464] applied to [609].
[661] [96] applied to [660].
[662] [661] applied to [468].
[663] [659] applied to [662].
[664] [612] applied to [663].
[665] [320] applied to [531].
[666] [473] applied to [506].
[667] [174] applied to [666].
[668] [667] applied to [609].
[669] [665] applied to [668].
[670] [479] applied to [506].
[671] [669] applied to [670].
[672] [664] applied to [671].
[673] [605] applied to [672].
[674] [534] applied to [673].
[675] [320] applied to [515].
[676] [162] applied to [666].
[677] [487] applied to [506].
[678] [676] applied to [677].
[679] [675] applied to [678].
[680] [493] applied to [506].
[681] [679] applied to [680].
[682] [674] applied to [681].
[683] [527] applied to [682].
[684] [509] applied to [683].
[685] [508] applied to [684].
[686] [507] applied to [685].
[687] the function of one explicit argument "h₂" of type [54], returning [686].
[688] [502] applied to [687].
[689] the function of one explicit argument "a._@._internal.0.Features.669139743._hygCtx._hyg.22" of type [27], returning [688].
[690] the function of one explicit argument "ℓ'" of type [1], returning [689].
[691] the function of one explicit argument "«weird name»" of type [1], returning [690].
[692] the function of one explicit argument "α₁" of type [1], returning [691].
The value (proof or definition) of unicode_names._proof_1_1 is [692].
```

## Declaration `Vec'._f`

Axioms used: none.

```text
[1] the universe Sort 1.
[2] the constant Nat.
[3] the constant Nat.below at universe levels (2).
[4] the function of one explicit argument "x._@.Features.4199705662._hygCtx._hyg.6" of type [2], returning [1].
[5] [3] applied to [4].
[6] the variable bound 0 binders out (0 = nearest).
[7] [5] applied to [6].
[8] for every explicit argument "f" of type [7], the type [1].
[9] for every explicit argument "x._@.Features.4199705662._hygCtx._hyg.6" of type [2], the type [8].
[10] for every explicit argument "α" of type [1], the type [9].
The type (statement) of Vec'._f is [10].
[11] the constant isEven.match_1 at universe levels (2).
[12] the function of one explicit argument "x._@.Features.4199705662._hygCtx.6.Features.4199705662._hygCtx._hyg.17" of type [2], returning [8].
[13] [11] applied to [12].
[14] the variable bound 1 binders out (0 = nearest).
[15] [13] applied to [14].
[16] the constant Unit.
[17] the constant OfNat.ofNat at universe levels (0).
[18] [17] applied to [2].
[19] the natural number literal 0.
[20] [18] applied to [19].
[21] the constant instOfNatNat.
[22] [21] applied to [19].
[23] [20] applied to [22].
[24] [5] applied to [23].
[25] the function of one explicit argument "x._@.Features.4199705662._hygCtx._hyg.38" of type [24], returning [16].
[26] the function of one explicit argument "_" of type [16], returning [25].
[27] [15] applied to [26].
[28] the constant Nat.succ.
[29] [28] applied to [6].
[30] [5] applied to [29].
[31] the constant Prod at universe levels (0, 0).
[32] the variable bound 4 binders out (0 = nearest).
[33] [31] applied to [32].
[34] field number 0 (counting from 0) of the PProd structure [6].
[35] [33] applied to [34].
[36] the function of one explicit argument "x._@.Features.4199705662._hygCtx._hyg.38" of type [30], returning [35].
[37] the function of one explicit argument "n" of type [2], returning [36].
[38] [27] applied to [37].
[39] [38] applied to [6].
[40] the function of one explicit argument "f" of type [7], returning [39].
[41] the function of one explicit argument "x._@.Features.4199705662._hygCtx._hyg.6" of type [2], returning [40].
[42] the function of one explicit argument "α" of type [1], returning [41].
The value (proof or definition) of Vec'._f is [42].
```

## Declaration `half._f`

Axioms used: none.

```text
[1] the constant Nat.
[2] the constant Nat.below at universe levels (1).
[3] the function of one explicit argument "x._@.Init.Prelude.427477602._hygCtx._hyg.10" of type [1], returning [1].
[4] [2] applied to [3].
[5] the variable bound 0 binders out (0 = nearest).
[6] [4] applied to [5].
[7] for every explicit argument "f" of type [6], the type [1].
[8] for every explicit argument "x._@.Init.Prelude.427477602._hygCtx._hyg.10" of type [1], the type [7].
The type (statement) of half._f is [8].
[9] the constant half.match_1 at universe levels (1).
[10] the function of one explicit argument "x._@.Init.Prelude.427477602._hygCtx.10.Init.Prelude.427477602._hygCtx._hyg.21" of type [1], returning [7].
[11] [9] applied to [10].
[12] the variable bound 1 binders out (0 = nearest).
[13] [11] applied to [12].
[14] the constant Unit.
[15] the constant OfNat.ofNat at universe levels (0).
[16] [15] applied to [1].
[17] the natural number literal 0.
[18] [16] applied to [17].
[19] the constant instOfNatNat.
[20] [19] applied to [17].
[21] [18] applied to [20].
[22] [4] applied to [21].
[23] the function of one explicit argument "x._@.Features.1294952987._hygCtx._hyg.41" of type [22], returning [21].
[24] the function of one explicit argument "_" of type [14], returning [23].
[25] [13] applied to [24].
[26] the natural number literal 1.
[27] [16] applied to [26].
[28] [19] applied to [26].
[29] [27] applied to [28].
[30] [4] applied to [29].
[31] the function of one explicit argument "x._@.Features.1294952987._hygCtx._hyg.41" of type [30], returning [21].
[32] the function of one explicit argument "_" of type [14], returning [31].
[33] [25] applied to [32].
[34] the constant Nat.succ.
[35] [34] applied to [5].
[36] [34] applied to [35].
[37] [4] applied to [36].
[38] the constant HAdd.hAdd at universe levels (0, 0, 0).
[39] [38] applied to [1].
[40] [39] applied to [1].
[41] [40] applied to [1].
[42] the constant instHAdd at universe levels (0).
[43] [42] applied to [1].
[44] the constant instAddNat.
[45] [43] applied to [44].
[46] [41] applied to [45].
[47] field number 1 (counting from 0) of the PProd structure [5].
[48] field number 0 (counting from 0) of the PProd structure [47].
[49] [46] applied to [48].
[50] [49] applied to [29].
[51] the function of one explicit argument "x._@.Features.1294952987._hygCtx._hyg.41" of type [37], returning [50].
[52] the function of one explicit argument "n" of type [1], returning [51].
[53] [33] applied to [52].
[54] [53] applied to [5].
[55] the function of one explicit argument "f" of type [6], returning [54].
[56] the function of one explicit argument "x._@.Features.1294952987._hygCtx._hyg.5" of type [1], returning [55].
The value (proof or definition) of half._f is [56].
```

## Declaration `Vec.sum._f`

Axioms used: none.

```text
[1] the constant Nat.
[2] the constant Vec.
[3] [2] applied to [1].
[4] the variable bound 0 binders out (0 = nearest).
[5] [3] applied to [4].
[6] the constant Vec.below at universe levels (1).
[7] [6] applied to [1].
[8] the function of one explicit argument "x._@.Features.2803572646._hygCtx._hyg.10" of type [5], returning [1].
[9] the function of one explicit argument "x._@.Features.2803572646._hygCtx._hyg.9" of type [1], returning [8].
[10] [7] applied to [9].
[11] the variable bound 1 binders out (0 = nearest).
[12] [10] applied to [11].
[13] [12] applied to [4].
[14] for every explicit argument "f" of type [13], the type [1].
[15] for every explicit argument "x._@.Features.2803572646._hygCtx._hyg.10" of type [5], the type [14].
[16] for every explicit argument "x._@.Features.2803572646._hygCtx._hyg.9" of type [1], the type [15].
The type (statement) of Vec.sum._f is [16].
[17] the constant Vec.sum.match_1 at universe levels (1).
[18] the function of one explicit argument "x._@.Features.2803572646._hygCtx.10.Features.2803572646._hygCtx._hyg.31" of type [5], returning [14].
[19] the function of one explicit argument "x._@.Features.2803572646._hygCtx.9.Features.2803572646._hygCtx._hyg.28" of type [1], returning [18].
[20] [17] applied to [19].
[21] the variable bound 2 binders out (0 = nearest).
[22] [20] applied to [21].
[23] [22] applied to [11].
[24] the constant Unit.
[25] the constant OfNat.ofNat at universe levels (0).
[26] [25] applied to [1].
[27] the natural number literal 0.
[28] [26] applied to [27].
[29] the constant instOfNatNat.
[30] [29] applied to [27].
[31] [28] applied to [30].
[32] [10] applied to [31].
[33] the constant Vec.nil.
[34] [33] applied to [1].
[35] [32] applied to [34].
[36] the function of one explicit argument "x._@.Features.2803572646._hygCtx._hyg.66" of type [35], returning [31].
[37] the function of one explicit argument "_" of type [24], returning [36].
[38] [23] applied to [37].
[39] the constant HAdd.hAdd at universe levels (0, 0, 0).
[40] [39] applied to [1].
[41] [40] applied to [1].
[42] [41] applied to [1].
[43] the constant instHAdd at universe levels (0).
[44] [43] applied to [1].
[45] the constant instAddNat.
[46] [44] applied to [45].
[47] [42] applied to [46].
[48] [47] applied to [11].
[49] the natural number literal 1.
[50] [26] applied to [49].
[51] [29] applied to [49].
[52] [50] applied to [51].
[53] [48] applied to [52].
[54] [10] applied to [53].
[55] the constant Vec.cons.
[56] [55] applied to [1].
[57] [56] applied to [21].
[58] [57] applied to [11].
[59] [58] applied to [4].
[60] [54] applied to [59].
[61] the variable bound 3 binders out (0 = nearest).
[62] [47] applied to [61].
[63] field number 0 (counting from 0) of the PProd structure [4].
[64] [62] applied to [63].
[65] the function of one explicit argument "x._@.Features.2803572646._hygCtx._hyg.66" of type [60], returning [64].
[66] the function of one explicit argument "v" of type [5], returning [65].
[67] the function of one explicit argument "n._@.Features.2803572646._hygCtx._hyg.49" of type [1], returning [66].
[68] the function of one explicit argument "a" of type [1], returning [67].
[69] [38] applied to [68].
[70] [69] applied to [4].
[71] the function of one explicit argument "f" of type [13], returning [70].
[72] the function of one explicit argument "x._@.Features.2803572646._hygCtx._hyg.10" of type [5], returning [71].
[73] the function of one explicit argument "x._@.Features.2803572646._hygCtx._hyg.9" of type [1], returning [72].
The value (proof or definition) of Vec.sum._f is [73].
```

## Declaration `Empty'.elim.match_1`

Axioms used: none.

Universe parameters: u_1.

```text
[1] the constant Empty'.
[2] the universe Sort u_1.
[3] for every explicit argument "e._@.Features.2135250726._hygCtx._hyg.12" of type [1], the type [2].
[4] the variable bound 1 binders out (0 = nearest).
[5] the variable bound 0 binders out (0 = nearest).
[6] [4] applied to [5].
[7] for every explicit argument "t" of type [1], the type [6].
[8] for every explicit argument "motive" of type [3], the type [7].
The type (statement) of Empty'.elim.match_1 is [8].
[9] the constant False.elim at universe levels (u_1).
[10] [9] applied to [6].
[11] the constant Empty'.casesOn at universe levels (0).
[12] the constant False.
[13] the function of one explicit argument "x" of type [1], returning [12].
[14] [11] applied to [13].
[15] [14] applied to [5].
[16] [10] applied to [15].
[17] the function of one explicit argument "e._@.Features.2135250726._hygCtx._hyg.12" of type [1], returning [16].
[18] the function of one explicit argument "motive" of type [3], returning [17].
The value (proof or definition) of Empty'.elim.match_1 is [18].
```

## Declaration `let_have._proof_1_2`

Axioms used: Quot.sound, propext.

```text
[1] the constant Nat.
[2] the constant Not.
[3] the constant Eq at universe levels (1).
[4] [3] applied to [1].
[5] the constant HMod.hMod at universe levels (0, 0, 0).
[6] [5] applied to [1].
[7] [6] applied to [1].
[8] [7] applied to [1].
[9] the constant instHMod at universe levels (0).
[10] [9] applied to [1].
[11] the constant Nat.instMod.
[12] [10] applied to [11].
[13] [8] applied to [12].
[14] the constant HAdd.hAdd at universe levels (0, 0, 0).
[15] [14] applied to [1].
[16] [15] applied to [1].
[17] [16] applied to [1].
[18] the constant instHAdd at universe levels (0).
[19] [18] applied to [1].
[20] the constant instAddNat.
[21] [19] applied to [20].
[22] [17] applied to [21].
[23] the constant HMul.hMul at universe levels (0, 0, 0).
[24] [23] applied to [1].
[25] [24] applied to [1].
[26] [25] applied to [1].
[27] the constant instHMul at universe levels (0).
[28] [27] applied to [1].
[29] the constant instMulNat.
[30] [28] applied to [29].
[31] [26] applied to [30].
[32] the constant OfNat.ofNat at universe levels (0).
[33] [32] applied to [1].
[34] the natural number literal 2.
[35] [33] applied to [34].
[36] the constant instOfNatNat.
[37] [36] applied to [34].
[38] [35] applied to [37].
[39] [31] applied to [38].
[40] the variable bound 0 binders out (0 = nearest).
[41] [39] applied to [40].
[42] [22] applied to [41].
[43] [42] applied to [38].
[44] [13] applied to [43].
[45] [44] applied to [38].
[46] [4] applied to [45].
[47] the natural number literal 0.
[48] [33] applied to [47].
[49] [36] applied to [47].
[50] [48] applied to [49].
[51] [46] applied to [50].
[52] [2] applied to [51].
[53] the constant False.
[54] for every explicit argument "a._@._internal.0.Features.2283316328._hygCtx._hyg.84" of type [52], the type [53].
[55] for every explicit argument "n" of type [1], the type [54].
The type (statement) of let_have._proof_1_2 is [55].
[56] the constant Or.elim.
[57] the constant LT.lt at universe levels (0).
[58] [57] applied to [1].
[59] the constant instLTNat.
[60] [58] applied to [59].
[61] the variable bound 1 binders out (0 = nearest).
[62] [39] applied to [61].
[63] [22] applied to [62].
[64] [63] applied to [38].
[65] [13] applied to [64].
[66] [65] applied to [38].
[67] [60] applied to [66].
[68] [67] applied to [50].
[69] [56] applied to [68].
[70] the constant GT.gt at universe levels (0).
[71] [70] applied to [1].
[72] [71] applied to [59].
[73] [72] applied to [66].
[74] [73] applied to [50].
[75] [69] applied to [74].
[76] [75] applied to [53].
[77] the constant Nat.lt_or_gt_of_ne.
[78] [77] applied to [66].
[79] [78] applied to [50].
[80] [79] applied to [40].
[81] [76] applied to [80].
[82] the constant Lean.Omega.Constraint.not_sat'_of_isImpossible.
[83] the constant Lean.Omega.Constraint.mk.
[84] the constant Option.some at universe levels (0).
[85] the constant Int.
[86] [84] applied to [85].
[87] the constant Neg.neg at universe levels (0).
[88] [87] applied to [85].
[89] the constant Int.instNegInt.
[90] [88] applied to [89].
[91] [32] applied to [85].
[92] the natural number literal 1.
[93] [91] applied to [92].
[94] the constant instOfNat.
[95] [94] applied to [92].
[96] [93] applied to [95].
[97] [90] applied to [96].
[98] [86] applied to [97].
[99] [83] applied to [98].
[100] [91] applied to [34].
[101] [94] applied to [34].
[102] [100] applied to [101].
[103] [90] applied to [102].
[104] [86] applied to [103].
[105] [99] applied to [104].
[106] [82] applied to [105].
[107] the constant of_decide_eq_true.
[108] the constant Bool.
[109] [3] applied to [108].
[110] the constant Lean.Omega.Constraint.isImpossible.
[111] [110] applied to [105].
[112] [109] applied to [111].
[113] the constant Bool.true.
[114] [112] applied to [113].
[115] [107] applied to [114].
[116] the constant instDecidableEqBool.
[117] [116] applied to [111].
[118] [117] applied to [113].
[119] [115] applied to [118].
[120] the constant id at universe levels (0).
[121] the constant Decidable.decide.
[122] [121] applied to [114].
[123] [122] applied to [118].
[124] [109] applied to [123].
[125] [124] applied to [113].
[126] [120] applied to [125].
[127] the constant Eq.refl at universe levels (1).
[128] [127] applied to [108].
[129] [128] applied to [113].
[130] [126] applied to [129].
[131] [119] applied to [130].
[132] [106] applied to [131].
[133] the constant List.cons at universe levels (0).
[134] [133] applied to [85].
[135] [134] applied to [96].
[136] [134] applied to [97].
[137] the constant List.nil at universe levels (0).
[138] [137] applied to [85].
[139] [136] applied to [138].
[140] [135] applied to [139].
[141] [132] applied to [140].
[142] the constant Lean.Omega.Coeffs.ofList.
[143] the constant Nat.cast at universe levels (0).
[144] [143] applied to [85].
[145] the constant instNatCastInt.
[146] [144] applied to [145].
[147] the variable bound 2 binders out (0 = nearest).
[148] [146] applied to [147].
[149] [134] applied to [148].
[150] the constant HDiv.hDiv at universe levels (0, 0, 0).
[151] [150] applied to [85].
[152] [151] applied to [85].
[153] [152] applied to [85].
[154] the constant instHDiv at universe levels (0).
[155] [154] applied to [85].
[156] the constant Int.instDiv.
[157] [155] applied to [156].
[158] [153] applied to [157].
[159] [39] applied to [147].
[160] [22] applied to [159].
[161] [160] applied to [38].
[162] [146] applied to [161].
[163] [158] applied to [162].
[164] [163] applied to [102].
[165] [134] applied to [164].
[166] [165] applied to [138].
[167] [149] applied to [166].
[168] [142] applied to [167].
[169] [141] applied to [168].
[170] the constant Lean.Omega.Constraint.combine_sat'.
[171] the constant Option.none at universe levels (0).
[172] [171] applied to [85].
[173] [99] applied to [172].
[174] [170] applied to [173].
[175] [83] applied to [172].
[176] [175] applied to [104].
[177] [174] applied to [176].
[178] [177] applied to [140].
[179] [178] applied to [168].
[180] the constant Lean.Omega.tidy_sat.
[181] [83] applied to [104].
[182] [181] applied to [172].
[183] [180] applied to [182].
[184] [134] applied to [102].
[185] [134] applied to [103].
[186] [185] applied to [138].
[187] [184] applied to [186].
[188] [183] applied to [187].
[189] [188] applied to [168].
[190] the constant Lean.Omega.Constraint.addInequality_sat.
[191] [190] applied to [102].
[192] [191] applied to [187].
[193] [192] applied to [168].
[194] the constant le_of_le_of_eq at universe levels (0).
[195] [194] applied to [85].
[196] [91] applied to [47].
[197] [94] applied to [47].
[198] [196] applied to [197].
[199] [195] applied to [198].
[200] the constant HSub.hSub at universe levels (0, 0, 0).
[201] [200] applied to [85].
[202] [201] applied to [85].
[203] [202] applied to [85].
[204] the constant instHSub at universe levels (0).
[205] [204] applied to [85].
[206] the constant Int.instSub.
[207] [205] applied to [206].
[208] [203] applied to [207].
[209] [208] applied to [162].
[210] [23] applied to [85].
[211] [210] applied to [85].
[212] [211] applied to [85].
[213] [27] applied to [85].
[214] the constant Int.instMul.
[215] [213] applied to [214].
[216] [212] applied to [215].
[217] [216] applied to [102].
[218] [217] applied to [164].
[219] [209] applied to [218].
[220] [199] applied to [219].
[221] the constant Lean.Omega.LinearCombo.eval.
[222] the constant Lean.Omega.LinearCombo.
[223] [200] applied to [222].
[224] [223] applied to [222].
[225] [224] applied to [222].
[226] [204] applied to [222].
[227] the constant Lean.Omega.LinearCombo.instSub.
[228] [226] applied to [227].
[229] [225] applied to [228].
[230] the constant Lean.Omega.LinearCombo.mk.
[231] [230] applied to [102].
[232] [184] applied to [138].
[233] [231] applied to [232].
[234] [229] applied to [233].
[235] [230] applied to [198].
[236] [134] applied to [198].
[237] [236] applied to [232].
[238] [235] applied to [237].
[239] [234] applied to [238].
[240] [221] applied to [239].
[241] [240] applied to [168].
[242] [220] applied to [241].
[243] the constant Int.instLEInt.
[244] [242] applied to [243].
[245] the constant Int.sub_nonneg_of_le.
[246] [245] applied to [162].
[247] [246] applied to [218].
[248] the constant Int.mul_ediv_self_le.
[249] [248] applied to [162].
[250] [249] applied to [102].
[251] the constant Ne at universe levels (1).
[252] [251] applied to [85].
[253] [252] applied to [102].
[254] [253] applied to [198].
[255] [107] applied to [254].
[256] the constant instDecidableNot.
[257] [3] applied to [85].
[258] [257] applied to [102].
[259] [258] applied to [198].
[260] [256] applied to [259].
[261] the constant Int.instDecidableEq.
[262] [261] applied to [102].
[263] [262] applied to [198].
[264] [260] applied to [263].
[265] [255] applied to [264].
[266] [121] applied to [254].
[267] [266] applied to [264].
[268] [109] applied to [267].
[269] [268] applied to [113].
[270] [120] applied to [269].
[271] [270] applied to [129].
[272] [265] applied to [271].
[273] [250] applied to [272].
[274] [247] applied to [273].
[275] [244] applied to [274].
[276] the constant Eq.trans at universe levels (1).
[277] [276] applied to [85].
[278] [277] applied to [219].
[279] [14] applied to [222].
[280] [279] applied to [222].
[281] [280] applied to [222].
[282] [18] applied to [222].
[283] the constant Lean.Omega.LinearCombo.instAdd.
[284] [282] applied to [283].
[285] [281] applied to [284].
[286] [235] applied to [232].
[287] [285] applied to [286].
[288] [231] applied to [138].
[289] [287] applied to [288].
[290] [221] applied to [289].
[291] [290] applied to [168].
[292] [208] applied to [291].
[293] the constant Lean.Omega.LinearCombo.mul.
[294] [293] applied to [288].
[295] [135] applied to [138].
[296] [236] applied to [295].
[297] [235] applied to [296].
[298] [294] applied to [297].
[299] [221] applied to [298].
[300] [299] applied to [168].
[301] [292] applied to [300].
[302] [278] applied to [301].
[303] [302] applied to [241].
[304] the constant Lean.Omega.Int.sub_congr.
[305] [304] applied to [162].
[306] [305] applied to [291].
[307] [306] applied to [218].
[308] [307] applied to [300].
[309] [277] applied to [162].
[310] [309] applied to [162].
[311] [310] applied to [291].
[312] [257] applied to [162].
[313] [312] applied to [162].
[314] [120] applied to [313].
[315] [127] applied to [85].
[316] [315] applied to [162].
[317] [314] applied to [316].
[318] [311] applied to [317].
[319] [14] applied to [85].
[320] [319] applied to [85].
[321] [320] applied to [85].
[322] [18] applied to [85].
[323] the constant Int.instAdd.
[324] [322] applied to [323].
[325] [321] applied to [324].
[326] [146] applied to [159].
[327] [325] applied to [326].
[328] [146] applied to [38].
[329] [327] applied to [328].
[330] [309] applied to [329].
[331] [330] applied to [291].
[332] the constant Int.natCast_add.
[333] [332] applied to [159].
[334] [333] applied to [38].
[335] [331] applied to [334].
[336] [277] applied to [329].
[337] [235] applied to [295].
[338] [294] applied to [337].
[339] [221] applied to [338].
[340] [339] applied to [168].
[341] [325] applied to [340].
[342] [221] applied to [288].
[343] [342] applied to [168].
[344] [341] applied to [343].
[345] [336] applied to [344].
[346] [345] applied to [291].
[347] the constant Lean.Omega.Int.add_congr.
[348] [347] applied to [326].
[349] [348] applied to [340].
[350] [349] applied to [328].
[351] [350] applied to [343].
[352] [277] applied to [326].
[353] [216] applied to [328].
[354] [353] applied to [148].
[355] [352] applied to [354].
[356] [355] applied to [340].
[357] the constant Int.natCast_mul.
[358] [357] applied to [38].
[359] [358] applied to [147].
[360] [356] applied to [359].
[361] [277] applied to [354].
[362] [216] applied to [343].
[363] the constant Lean.Omega.LinearCombo.coordinate.
[364] [363] applied to [50].
[365] [221] applied to [364].
[366] [365] applied to [168].
[367] [362] applied to [366].
[368] [361] applied to [367].
[369] [368] applied to [340].
[370] the constant Lean.Omega.Int.mul_congr.
[371] [370] applied to [328].
[372] [371] applied to [343].
[373] [372] applied to [148].
[374] [373] applied to [366].
[375] [257] applied to [328].
[376] [375] applied to [343].
[377] [120] applied to [376].
[378] [315] applied to [328].
[379] [377] applied to [378].
[380] [374] applied to [379].
[381] the constant Eq.symm at universe levels (1).
[382] [381] applied to [85].
[383] [382] applied to [366].
[384] [383] applied to [148].
[385] the constant Lean.Omega.LinearCombo.coordinate_eval_0.
[386] [385] applied to [148].
[387] [386] applied to [166].
[388] [384] applied to [387].
[389] [380] applied to [388].
[390] [369] applied to [389].
[391] [382] applied to [340].
[392] [221] applied to [337].
[393] [392] applied to [168].
[394] [362] applied to [393].
[395] [391] applied to [394].
[396] the constant Lean.Omega.LinearCombo.mul_eval.
[397] [396] applied to [288].
[398] [397] applied to [337].
[399] [398] applied to [168].
[400] the constant Or.
[401] the constant Lean.Omega.Coeffs.isZero.
[402] [401] applied to [138].
[403] [400] applied to [402].
[404] [401] applied to [295].
[405] [403] applied to [404].
[406] [107] applied to [405].
[407] the constant instDecidableOr.
[408] [407] applied to [402].
[409] [408] applied to [404].
[410] the constant List.decidableBAll at universe levels (0).
[411] [410] applied to [85].
[412] [257] applied to [40].
[413] [412] applied to [198].
[414] the function of one explicit argument "_a" of type [85], returning [413].
[415] [411] applied to [414].
[416] [261] applied to [40].
[417] [416] applied to [198].
[418] the function of one explicit argument "a" of type [85], returning [417].
[419] [415] applied to [418].
[420] [419] applied to [138].
[421] [409] applied to [420].
[422] [419] applied to [295].
[423] [421] applied to [422].
[424] [406] applied to [423].
[425] [121] applied to [405].
[426] [425] applied to [423].
[427] [109] applied to [426].
[428] [427] applied to [113].
[429] [120] applied to [428].
[430] [429] applied to [129].
[431] [424] applied to [430].
[432] [399] applied to [431].
[433] [395] applied to [432].
[434] [390] applied to [433].
[435] [360] applied to [434].
[436] [351] applied to [435].
[437] [436] applied to [379].
[438] [346] applied to [437].
[439] [382] applied to [291].
[440] [221] applied to [286].
[441] [440] applied to [168].
[442] [325] applied to [441].
[443] [442] applied to [343].
[444] [439] applied to [443].
[445] the constant Lean.Omega.LinearCombo.add_eval.
[446] [445] applied to [286].
[447] [446] applied to [288].
[448] [447] applied to [168].
[449] [444] applied to [448].
[450] [438] applied to [449].
[451] [335] applied to [450].
[452] [318] applied to [451].
[453] [308] applied to [452].
[454] [277] applied to [218].
[455] [33] applied to [92].
[456] [36] applied to [92].
[457] [455] applied to [456].
[458] [363] applied to [457].
[459] [221] applied to [458].
[460] [459] applied to [168].
[461] [362] applied to [460].
[462] [454] applied to [461].
[463] [462] applied to [300].
[464] [370] applied to [102].
[465] [464] applied to [343].
[466] [465] applied to [164].
[467] [466] applied to [460].
[468] [258] applied to [343].
[469] [120] applied to [468].
[470] [315] applied to [102].
[471] [469] applied to [470].
[472] [467] applied to [471].
[473] [382] applied to [460].
[474] [473] applied to [164].
[475] the constant Lean.Omega.LinearCombo.coordinate_eval_1.
[476] [475] applied to [148].
[477] [476] applied to [164].
[478] [477] applied to [138].
[479] [474] applied to [478].
[480] [472] applied to [479].
[481] [463] applied to [480].
[482] [382] applied to [300].
[483] [221] applied to [297].
[484] [483] applied to [168].
[485] [362] applied to [484].
[486] [482] applied to [485].
[487] [397] applied to [297].
[488] [487] applied to [168].
[489] [401] applied to [296].
[490] [403] applied to [489].
[491] [107] applied to [490].
[492] [408] applied to [489].
[493] [492] applied to [420].
[494] [419] applied to [296].
[495] [493] applied to [494].
[496] [491] applied to [495].
[497] [121] applied to [490].
[498] [497] applied to [495].
[499] [109] applied to [498].
[500] [499] applied to [113].
[501] [120] applied to [500].
[502] [501] applied to [129].
[503] [496] applied to [502].
[504] [488] applied to [503].
[505] [486] applied to [504].
[506] [481] applied to [505].
[507] [453] applied to [506].
[508] [303] applied to [507].
[509] [382] applied to [241].
[510] [221] applied to [233].
[511] [510] applied to [168].
[512] [208] applied to [511].
[513] [221] applied to [238].
[514] [513] applied to [168].
[515] [512] applied to [514].
[516] [509] applied to [515].
[517] the constant Lean.Omega.LinearCombo.sub_eval.
[518] [517] applied to [233].
[519] [518] applied to [238].
[520] [519] applied to [168].
[521] [516] applied to [520].
[522] [508] applied to [521].
[523] [275] applied to [522].
[524] [193] applied to [523].
[525] [189] applied to [524].
[526] [179] applied to [525].
[527] the natural number literal 3.
[528] [91] applied to [527].
[529] [94] applied to [527].
[530] [528] applied to [529].
[531] [86] applied to [530].
[532] [83] applied to [531].
[533] [532] applied to [172].
[534] [180] applied to [533].
[535] [185] applied to [232].
[536] [534] applied to [535].
[537] [536] applied to [168].
[538] [90] applied to [530].
[539] [190] applied to [538].
[540] [539] applied to [535].
[541] [540] applied to [168].
[542] [146] applied to [50].
[543] [208] applied to [542].
[544] [13] applied to [161].
[545] [544] applied to [38].
[546] [146] applied to [545].
[547] [325] applied to [546].
[548] [547] applied to [96].
[549] [543] applied to [548].
[550] [199] applied to [549].
[551] [235] applied to [138].
[552] [229] applied to [551].
[553] [230] applied to [530].
[554] [553] applied to [187].
[555] [552] applied to [554].
[556] [221] applied to [555].
[557] [556] applied to [168].
[558] [550] applied to [557].
[559] [558] applied to [243].
[560] [245] applied to [542].
[561] [560] applied to [548].
[562] the constant Int.add_one_le_of_lt.
[563] [562] applied to [546].
[564] [563] applied to [542].
[565] the constant Lean.Omega.Int.ofNat_lt_of_lt.
[566] [565] applied to [545].
[567] [566] applied to [50].
[568] [567] applied to [40].
[569] [564] applied to [568].
[570] [561] applied to [569].
[571] [559] applied to [570].
[572] [277] applied to [549].
[573] [221] applied to [551].
[574] [573] applied to [168].
[575] [208] applied to [574].
[576] [231] applied to [187].
[577] [285] applied to [576].
[578] [230] applied to [96].
[579] [578] applied to [138].
[580] [577] applied to [579].
[581] [221] applied to [580].
[582] [581] applied to [168].
[583] [575] applied to [582].
[584] [572] applied to [583].
[585] [584] applied to [557].
[586] [304] applied to [542].
[587] [586] applied to [574].
[588] [587] applied to [548].
[589] [588] applied to [582].
[590] [257] applied to [542].
[591] [590] applied to [574].
[592] [120] applied to [591].
[593] [315] applied to [542].
[594] [592] applied to [593].
[595] [589] applied to [594].
[596] [277] applied to [548].
[597] [325] applied to [241].
[598] [221] applied to [579].
[599] [598] applied to [168].
[600] [597] applied to [599].
[601] [596] applied to [600].
[602] [601] applied to [582].
[603] [347] applied to [546].
[604] [603] applied to [241].
[605] [604] applied to [96].
[606] [605] applied to [599].
[607] [277] applied to [546].
[608] [5] applied to [85].
[609] [608] applied to [85].
[610] [609] applied to [85].
[611] [9] applied to [85].
[612] the constant Int.instMod.
[613] [611] applied to [612].
[614] [610] applied to [613].
[615] [614] applied to [162].
[616] [615] applied to [328].
[617] [607] applied to [616].
[618] [617] applied to [241].
[619] the constant Int.natCast_emod.
[620] [619] applied to [161].
[621] [620] applied to [38].
[622] [618] applied to [621].
[623] [615] applied to [102].
[624] [277] applied to [623].
[625] [624] applied to [219].
[626] [625] applied to [241].
[627] the constant Int.emod_def.
[628] [627] applied to [162].
[629] [628] applied to [102].
[630] [626] applied to [629].
[631] [630] applied to [522].
[632] [622] applied to [631].
[633] [606] applied to [632].
[634] [257] applied to [96].
[635] [634] applied to [599].
[636] [120] applied to [635].
[637] [315] applied to [96].
[638] [636] applied to [637].
[639] [633] applied to [638].
[640] [602] applied to [639].
[641] [382] applied to [582].
[642] [221] applied to [576].
[643] [642] applied to [168].
[644] [325] applied to [643].
[645] [644] applied to [599].
[646] [641] applied to [645].
[647] [445] applied to [576].
[648] [647] applied to [579].
[649] [648] applied to [168].
[650] [646] applied to [649].
[651] [640] applied to [650].
[652] [595] applied to [651].
[653] [585] applied to [652].
[654] [382] applied to [557].
[655] [221] applied to [554].
[656] [655] applied to [168].
[657] [575] applied to [656].
[658] [654] applied to [657].
[659] [517] applied to [551].
[660] [659] applied to [554].
[661] [660] applied to [168].
[662] [658] applied to [661].
[663] [653] applied to [662].
[664] [571] applied to [663].
[665] [541] applied to [664].
[666] [537] applied to [665].
[667] [526] applied to [666].
[668] [169] applied to [667].
[669] the function of one explicit argument "h₁" of type [68], returning [668].
[670] [81] applied to [669].
[671] [86] applied to [198].
[672] [83] applied to [671].
[673] [672] applied to [98].
[674] [82] applied to [673].
[675] [110] applied to [673].
[676] [109] applied to [675].
[677] [676] applied to [113].
[678] [107] applied to [677].
[679] [116] applied to [675].
[680] [679] applied to [113].
[681] [678] applied to [680].
[682] [121] applied to [677].
[683] [682] applied to [680].
[684] [109] applied to [683].
[685] [684] applied to [113].
[686] [120] applied to [685].
[687] [686] applied to [129].
[688] [681] applied to [687].
[689] [674] applied to [688].
[690] [689] applied to [140].
[691] [690] applied to [168].
[692] [175] applied to [98].
[693] [170] applied to [692].
[694] [672] applied to [172].
[695] [693] applied to [694].
[696] [695] applied to [140].
[697] [696] applied to [168].
[698] [86] applied to [96].
[699] [83] applied to [698].
[700] [699] applied to [172].
[701] [180] applied to [700].
[702] [701] applied to [535].
[703] [702] applied to [168].
[704] [190] applied to [97].
[705] [704] applied to [535].
[706] [705] applied to [168].
[707] [325] applied to [218].
[708] [707] applied to [102].
[709] [208] applied to [708].
[710] [325] applied to [162].
[711] [710] applied to [96].
[712] [709] applied to [711].
[713] [199] applied to [712].
[714] [231] applied to [237].
[715] [229] applied to [714].
[716] [553] applied to [232].
[717] [715] applied to [716].
[718] [221] applied to [717].
[719] [718] applied to [168].
[720] [713] applied to [719].
[721] [720] applied to [243].
[722] [245] applied to [708].
[723] [722] applied to [711].
[724] [562] applied to [162].
[725] [724] applied to [708].
[726] the constant Int.lt_mul_ediv_self_add.
[727] [726] applied to [162].
[728] [727] applied to [102].
[729] [57] applied to [85].
[730] the constant Int.instLTInt.
[731] [729] applied to [730].
[732] [731] applied to [198].
[733] [732] applied to [102].
[734] [107] applied to [733].
[735] the constant Int.decLt.
[736] [735] applied to [198].
[737] [736] applied to [102].
[738] [734] applied to [737].
[739] [121] applied to [733].
[740] [739] applied to [737].
[741] [109] applied to [740].
[742] [741] applied to [113].
[743] [120] applied to [742].
[744] [743] applied to [129].
[745] [738] applied to [744].
[746] [728] applied to [745].
[747] [725] applied to [746].
[748] [723] applied to [747].
[749] [721] applied to [748].
[750] [277] applied to [712].
[751] [285] applied to [238].
[752] [751] applied to [288].
[753] [221] applied to [752].
[754] [753] applied to [168].
[755] [208] applied to [754].
[756] [285] applied to [233].
[757] [756] applied to [579].
[758] [221] applied to [757].
[759] [758] applied to [168].
[760] [755] applied to [759].
[761] [750] applied to [760].
[762] [761] applied to [719].
[763] [304] applied to [708].
[764] [763] applied to [754].
[765] [764] applied to [711].
[766] [765] applied to [759].
[767] [277] applied to [708].
[768] [325] applied to [300].
[769] [768] applied to [343].
[770] [767] applied to [769].
[771] [770] applied to [754].
[772] [347] applied to [218].
[773] [772] applied to [300].
[774] [773] applied to [102].
[775] [774] applied to [343].
[776] [775] applied to [506].
[777] [776] applied to [471].
[778] [771] applied to [777].
[779] [382] applied to [754].
[780] [325] applied to [514].
[781] [780] applied to [343].
[782] [779] applied to [781].
[783] [445] applied to [238].
[784] [783] applied to [288].
[785] [784] applied to [168].
[786] [782] applied to [785].
[787] [778] applied to [786].
[788] [766] applied to [787].
[789] [277] applied to [711].
[790] [325] applied to [291].
[791] [790] applied to [599].
[792] [789] applied to [791].
[793] [792] applied to [759].
[794] [347] applied to [162].
[795] [794] applied to [291].
[796] [795] applied to [96].
[797] [796] applied to [599].
[798] [797] applied to [452].
[799] [798] applied to [638].
[800] [793] applied to [799].
[801] [382] applied to [759].
[802] [325] applied to [511].
[803] [802] applied to [599].
[804] [801] applied to [803].
[805] [445] applied to [233].
[806] [805] applied to [579].
[807] [806] applied to [168].
[808] [804] applied to [807].
[809] [800] applied to [808].
[810] [788] applied to [809].
[811] [762] applied to [810].
[812] [382] applied to [719].
[813] [221] applied to [714].
[814] [813] applied to [168].
[815] [208] applied to [814].
[816] [221] applied to [716].
[817] [816] applied to [168].
[818] [815] applied to [817].
[819] [812] applied to [818].
[820] [517] applied to [714].
[821] [820] applied to [716].
[822] [821] applied to [168].
[823] [819] applied to [822].
[824] [811] applied to [823].
[825] [749] applied to [824].
[826] [706] applied to [825].
[827] [703] applied to [826].
[828] [697] applied to [827].
[829] [180] applied to [173].
[830] [829] applied to [187].
[831] [830] applied to [168].
[832] [190] applied to [96].
[833] [832] applied to [187].
[834] [833] applied to [168].
[835] [208] applied to [546].
[836] [325] applied to [542].
[837] [836] applied to [96].
[838] [835] applied to [837].
[839] [199] applied to [838].
[840] [229] applied to [576].
[841] [840] applied to [579].
[842] [221] applied to [841].
[843] [842] applied to [168].
[844] [839] applied to [843].
[845] [844] applied to [243].
[846] [245] applied to [546].
[847] [846] applied to [837].
[848] [562] applied to [542].
[849] [848] applied to [546].
[850] [565] applied to [50].
[851] [850] applied to [545].
[852] [851] applied to [40].
[853] [849] applied to [852].
[854] [847] applied to [853].
[855] [845] applied to [854].
[856] [277] applied to [838].
[857] [208] applied to [241].
[858] [857] applied to [599].
[859] [856] applied to [858].
[860] [859] applied to [843].
[861] [304] applied to [546].
[862] [861] applied to [241].
[863] [862] applied to [837].
[864] [863] applied to [599].
[865] [864] applied to [632].
[866] [257] applied to [837].
[867] [866] applied to [599].
[868] [120] applied to [867].
[869] [315] applied to [837].
[870] [868] applied to [869].
[871] [865] applied to [870].
[872] [860] applied to [871].
[873] [382] applied to [843].
[874] [208] applied to [643].
[875] [874] applied to [599].
[876] [873] applied to [875].
[877] [517] applied to [576].
[878] [877] applied to [579].
[879] [878] applied to [168].
[880] [876] applied to [879].
[881] [872] applied to [880].
[882] [855] applied to [881].
[883] [834] applied to [882].
[884] [831] applied to [883].
[885] [828] applied to [884].
[886] [691] applied to [885].
[887] the function of one explicit argument "h₂" of type [74], returning [886].
[888] [670] applied to [887].
[889] the function of one explicit argument "a._@._internal.0.Features.2283316328._hygCtx._hyg.84" of type [52], returning [888].
[890] the function of one explicit argument "n" of type [1], returning [889].
The value (proof or definition) of let_have._proof_1_2 is [890].
```

## Declaration `let_have._proof_1_1`

Axioms used: Quot.sound, propext.

```text
[1] the constant Nat.
[2] the constant Not.
[3] the constant GT.gt at universe levels (0).
[4] [3] applied to [1].
[5] the constant instLTNat.
[6] [4] applied to [5].
[7] the constant HAdd.hAdd at universe levels (0, 0, 0).
[8] [7] applied to [1].
[9] [8] applied to [1].
[10] [9] applied to [1].
[11] the constant instHAdd at universe levels (0).
[12] [11] applied to [1].
[13] the constant instAddNat.
[14] [12] applied to [13].
[15] [10] applied to [14].
[16] the constant HMul.hMul at universe levels (0, 0, 0).
[17] [16] applied to [1].
[18] [17] applied to [1].
[19] [18] applied to [1].
[20] the constant instHMul at universe levels (0).
[21] [20] applied to [1].
[22] the constant instMulNat.
[23] [21] applied to [22].
[24] [19] applied to [23].
[25] the constant OfNat.ofNat at universe levels (0).
[26] [25] applied to [1].
[27] the natural number literal 2.
[28] [26] applied to [27].
[29] the constant instOfNatNat.
[30] [29] applied to [27].
[31] [28] applied to [30].
[32] [24] applied to [31].
[33] the variable bound 0 binders out (0 = nearest).
[34] [32] applied to [33].
[35] [15] applied to [34].
[36] [35] applied to [31].
[37] [6] applied to [36].
[38] [37] applied to [33].
[39] [2] applied to [38].
[40] the constant False.
[41] for every explicit argument "a._@._internal.0.Features.2283316328._hygCtx._hyg.72" of type [39], the type [40].
[42] for every explicit argument "n" of type [1], the type [41].
The type (statement) of let_have._proof_1_1 is [42].
[43] the constant Lean.Omega.Constraint.not_sat'_of_isImpossible.
[44] the constant Lean.Omega.Constraint.mk.
[45] the constant Option.some at universe levels (0).
[46] the constant Int.
[47] [45] applied to [46].
[48] [25] applied to [46].
[49] the natural number literal 0.
[50] [48] applied to [49].
[51] the constant instOfNat.
[52] [51] applied to [49].
[53] [50] applied to [52].
[54] [47] applied to [53].
[55] [44] applied to [54].
[56] the constant Neg.neg at universe levels (0).
[57] [56] applied to [46].
[58] the constant Int.instNegInt.
[59] [57] applied to [58].
[60] [48] applied to [27].
[61] [51] applied to [27].
[62] [60] applied to [61].
[63] [59] applied to [62].
[64] [47] applied to [63].
[65] [55] applied to [64].
[66] [43] applied to [65].
[67] the constant of_decide_eq_true.
[68] the constant Eq at universe levels (1).
[69] the constant Bool.
[70] [68] applied to [69].
[71] the constant Lean.Omega.Constraint.isImpossible.
[72] [71] applied to [65].
[73] [70] applied to [72].
[74] the constant Bool.true.
[75] [73] applied to [74].
[76] [67] applied to [75].
[77] the constant instDecidableEqBool.
[78] [77] applied to [72].
[79] [78] applied to [74].
[80] [76] applied to [79].
[81] the constant id at universe levels (0).
[82] the constant Decidable.decide.
[83] [82] applied to [75].
[84] [83] applied to [79].
[85] [70] applied to [84].
[86] [85] applied to [74].
[87] [81] applied to [86].
[88] the constant Eq.refl at universe levels (1).
[89] [88] applied to [69].
[90] [89] applied to [74].
[91] [87] applied to [90].
[92] [80] applied to [91].
[93] [66] applied to [92].
[94] the constant List.cons at universe levels (0).
[95] [94] applied to [46].
[96] the natural number literal 1.
[97] [48] applied to [96].
[98] [51] applied to [96].
[99] [97] applied to [98].
[100] [95] applied to [99].
[101] the constant List.nil at universe levels (0).
[102] [101] applied to [46].
[103] [100] applied to [102].
[104] [93] applied to [103].
[105] the constant Lean.Omega.Coeffs.ofList.
[106] the constant Nat.cast at universe levels (0).
[107] [106] applied to [46].
[108] the constant instNatCastInt.
[109] [107] applied to [108].
[110] the variable bound 1 binders out (0 = nearest).
[111] [109] applied to [110].
[112] [95] applied to [111].
[113] [112] applied to [102].
[114] [105] applied to [113].
[115] [104] applied to [114].
[116] the constant Lean.Omega.Constraint.combine_sat'.
[117] the constant Option.none at universe levels (0).
[118] [117] applied to [46].
[119] [55] applied to [118].
[120] [116] applied to [119].
[121] [44] applied to [118].
[122] [121] applied to [64].
[123] [120] applied to [122].
[124] [123] applied to [103].
[125] [124] applied to [114].
[126] the constant Lean.Omega.Constraint.addInequality_sat.
[127] [126] applied to [53].
[128] [127] applied to [103].
[129] [128] applied to [114].
[130] the constant le_of_le_of_eq at universe levels (0).
[131] [130] applied to [46].
[132] [131] applied to [53].
[133] [132] applied to [111].
[134] the constant Lean.Omega.LinearCombo.eval.
[135] the constant Lean.Omega.LinearCombo.coordinate.
[136] [26] applied to [49].
[137] [29] applied to [49].
[138] [136] applied to [137].
[139] [135] applied to [138].
[140] [134] applied to [139].
[141] [140] applied to [114].
[142] [133] applied to [141].
[143] the constant Int.instLEInt.
[144] [142] applied to [143].
[145] the constant Int.natCast_nonneg.
[146] [145] applied to [110].
[147] [144] applied to [146].
[148] the constant Eq.symm at universe levels (1).
[149] [148] applied to [46].
[150] [149] applied to [141].
[151] [150] applied to [111].
[152] the constant Lean.Omega.LinearCombo.coordinate_eval_0.
[153] [152] applied to [111].
[154] [153] applied to [102].
[155] [151] applied to [154].
[156] [147] applied to [155].
[157] [129] applied to [156].
[158] [125] applied to [157].
[159] the constant Lean.Omega.tidy_sat.
[160] [47] applied to [62].
[161] [44] applied to [160].
[162] [161] applied to [118].
[163] [159] applied to [162].
[164] [59] applied to [99].
[165] [95] applied to [164].
[166] [165] applied to [102].
[167] [163] applied to [166].
[168] [167] applied to [114].
[169] [126] applied to [63].
[170] [169] applied to [166].
[171] [170] applied to [114].
[172] the constant HSub.hSub at universe levels (0, 0, 0).
[173] [172] applied to [46].
[174] [173] applied to [46].
[175] [174] applied to [46].
[176] the constant instHSub at universe levels (0).
[177] [176] applied to [46].
[178] the constant Int.instSub.
[179] [177] applied to [178].
[180] [175] applied to [179].
[181] [180] applied to [111].
[182] [32] applied to [110].
[183] [15] applied to [182].
[184] [183] applied to [31].
[185] [109] applied to [184].
[186] [181] applied to [185].
[187] [132] applied to [186].
[188] the constant Lean.Omega.LinearCombo.
[189] [172] applied to [188].
[190] [189] applied to [188].
[191] [190] applied to [188].
[192] [176] applied to [188].
[193] the constant Lean.Omega.LinearCombo.instSub.
[194] [192] applied to [193].
[195] [191] applied to [194].
[196] the constant Lean.Omega.LinearCombo.mk.
[197] [196] applied to [53].
[198] [197] applied to [103].
[199] [195] applied to [198].
[200] [196] applied to [62].
[201] [95] applied to [62].
[202] [201] applied to [102].
[203] [200] applied to [202].
[204] [199] applied to [203].
[205] [134] applied to [204].
[206] [205] applied to [114].
[207] [187] applied to [206].
[208] [207] applied to [143].
[209] the constant Int.sub_nonneg_of_le.
[210] [209] applied to [111].
[211] [210] applied to [185].
[212] the constant Lean.Omega.Int.ofNat_le_of_le.
[213] [212] applied to [184].
[214] [213] applied to [110].
[215] the constant Nat.le_of_not_lt.
[216] [215] applied to [110].
[217] [216] applied to [184].
[218] [217] applied to [33].
[219] [214] applied to [218].
[220] [211] applied to [219].
[221] [208] applied to [220].
[222] the constant Eq.trans at universe levels (1).
[223] [222] applied to [46].
[224] [223] applied to [186].
[225] [180] applied to [141].
[226] [7] applied to [188].
[227] [226] applied to [188].
[228] [227] applied to [188].
[229] [11] applied to [188].
[230] the constant Lean.Omega.LinearCombo.instAdd.
[231] [229] applied to [230].
[232] [228] applied to [231].
[233] [197] applied to [202].
[234] [232] applied to [233].
[235] [200] applied to [102].
[236] [234] applied to [235].
[237] [134] applied to [236].
[238] [237] applied to [114].
[239] [225] applied to [238].
[240] [224] applied to [239].
[241] [240] applied to [206].
[242] the constant Lean.Omega.Int.sub_congr.
[243] [242] applied to [111].
[244] [243] applied to [141].
[245] [244] applied to [185].
[246] [245] applied to [238].
[247] [246] applied to [155].
[248] [223] applied to [185].
[249] [248] applied to [185].
[250] [249] applied to [238].
[251] [68] applied to [46].
[252] [251] applied to [185].
[253] [252] applied to [185].
[254] [81] applied to [253].
[255] [88] applied to [46].
[256] [255] applied to [185].
[257] [254] applied to [256].
[258] [250] applied to [257].
[259] [7] applied to [46].
[260] [259] applied to [46].
[261] [260] applied to [46].
[262] [11] applied to [46].
[263] the constant Int.instAdd.
[264] [262] applied to [263].
[265] [261] applied to [264].
[266] [109] applied to [182].
[267] [265] applied to [266].
[268] [109] applied to [31].
[269] [267] applied to [268].
[270] [248] applied to [269].
[271] [270] applied to [238].
[272] the constant Int.natCast_add.
[273] [272] applied to [182].
[274] [273] applied to [31].
[275] [271] applied to [274].
[276] [223] applied to [269].
[277] the constant Lean.Omega.LinearCombo.mul.
[278] [277] applied to [235].
[279] [278] applied to [198].
[280] [134] applied to [279].
[281] [280] applied to [114].
[282] [265] applied to [281].
[283] [134] applied to [235].
[284] [283] applied to [114].
[285] [282] applied to [284].
[286] [276] applied to [285].
[287] [286] applied to [238].
[288] the constant Lean.Omega.Int.add_congr.
[289] [288] applied to [266].
[290] [289] applied to [281].
[291] [290] applied to [268].
[292] [291] applied to [284].
[293] [223] applied to [266].
[294] [16] applied to [46].
[295] [294] applied to [46].
[296] [295] applied to [46].
[297] [20] applied to [46].
[298] the constant Int.instMul.
[299] [297] applied to [298].
[300] [296] applied to [299].
[301] [300] applied to [268].
[302] [301] applied to [111].
[303] [293] applied to [302].
[304] [303] applied to [281].
[305] the constant Int.natCast_mul.
[306] [305] applied to [31].
[307] [306] applied to [110].
[308] [304] applied to [307].
[309] [223] applied to [302].
[310] [300] applied to [284].
[311] [310] applied to [141].
[312] [309] applied to [311].
[313] [312] applied to [281].
[314] the constant Lean.Omega.Int.mul_congr.
[315] [314] applied to [268].
[316] [315] applied to [284].
[317] [316] applied to [111].
[318] [317] applied to [141].
[319] [251] applied to [268].
[320] [319] applied to [284].
[321] [81] applied to [320].
[322] [255] applied to [268].
[323] [321] applied to [322].
[324] [318] applied to [323].
[325] [324] applied to [155].
[326] [313] applied to [325].
[327] [149] applied to [281].
[328] [134] applied to [198].
[329] [328] applied to [114].
[330] [310] applied to [329].
[331] [327] applied to [330].
[332] the constant Lean.Omega.LinearCombo.mul_eval.
[333] [332] applied to [235].
[334] [333] applied to [198].
[335] [334] applied to [114].
[336] the constant Or.
[337] the constant Lean.Omega.Coeffs.isZero.
[338] [337] applied to [102].
[339] [336] applied to [338].
[340] [337] applied to [103].
[341] [339] applied to [340].
[342] [67] applied to [341].
[343] the constant instDecidableOr.
[344] [343] applied to [338].
[345] [344] applied to [340].
[346] the constant List.decidableBAll at universe levels (0).
[347] [346] applied to [46].
[348] [251] applied to [33].
[349] [348] applied to [53].
[350] the function of one explicit argument "_a" of type [46], returning [349].
[351] [347] applied to [350].
[352] the constant Int.instDecidableEq.
[353] [352] applied to [33].
[354] [353] applied to [53].
[355] the function of one explicit argument "a" of type [46], returning [354].
[356] [351] applied to [355].
[357] [356] applied to [102].
[358] [345] applied to [357].
[359] [356] applied to [103].
[360] [358] applied to [359].
[361] [342] applied to [360].
[362] [82] applied to [341].
[363] [362] applied to [360].
[364] [70] applied to [363].
[365] [364] applied to [74].
[366] [81] applied to [365].
[367] [366] applied to [90].
[368] [361] applied to [367].
[369] [335] applied to [368].
[370] [331] applied to [369].
[371] [326] applied to [370].
[372] [308] applied to [371].
[373] [292] applied to [372].
[374] [373] applied to [323].
[375] [287] applied to [374].
[376] [149] applied to [238].
[377] [134] applied to [233].
[378] [377] applied to [114].
[379] [265] applied to [378].
[380] [379] applied to [284].
[381] [376] applied to [380].
[382] the constant Lean.Omega.LinearCombo.add_eval.
[383] [382] applied to [233].
[384] [383] applied to [235].
[385] [384] applied to [114].
[386] [381] applied to [385].
[387] [375] applied to [386].
[388] [275] applied to [387].
[389] [258] applied to [388].
[390] [247] applied to [389].
[391] [241] applied to [390].
[392] [149] applied to [206].
[393] [180] applied to [329].
[394] [134] applied to [203].
[395] [394] applied to [114].
[396] [393] applied to [395].
[397] [392] applied to [396].
[398] the constant Lean.Omega.LinearCombo.sub_eval.
[399] [398] applied to [198].
[400] [399] applied to [203].
[401] [400] applied to [114].
[402] [397] applied to [401].
[403] [391] applied to [402].
[404] [221] applied to [403].
[405] [171] applied to [404].
[406] [168] applied to [405].
[407] [158] applied to [406].
[408] [115] applied to [407].
[409] the function of one explicit argument "a._@._internal.0.Features.2283316328._hygCtx._hyg.72" of type [39], returning [408].
[410] the function of one explicit argument "n" of type [1], returning [409].
The value (proof or definition) of let_have._proof_1_1 is [410].
```

## Declaration `ack._unary`

Axioms used: Quot.sound, propext.

```text
[1] the constant PSigma at universe levels (1, 1).
[2] the constant Nat.
[3] [1] applied to [2].
[4] the function of one explicit argument "x._@.Init.Prelude.427477602._hygCtx._hyg.10" of type [2], returning [2].
[5] [3] applied to [4].
[6] for every explicit argument "_x" of type [5], the type [2].
The type (statement) of ack._unary is [6].
[7] the constant WellFounded.fix at universe levels (1, 1).
[8] [7] applied to [5].
[9] the function of one explicit argument "_x" of type [5], returning [2].
[10] [8] applied to [9].
[11] the constant invImage at universe levels (1, 1).
[12] [11] applied to [5].
[13] the constant Prod at universe levels (0, 0).
[14] [13] applied to [2].
[15] [14] applied to [2].
[16] [12] applied to [15].
[17] the constant PSigma.casesOn at universe levels (1, 1, 1).
[18] [17] applied to [2].
[19] [18] applied to [4].
[20] the function of one explicit argument "_x" of type [5], returning [15].
[21] [19] applied to [20].
[22] the variable bound 0 binders out (0 = nearest).
[23] [21] applied to [22].
[24] the constant Prod.mk at universe levels (0, 0).
[25] [24] applied to [2].
[26] [25] applied to [2].
[27] the variable bound 1 binders out (0 = nearest).
[28] [26] applied to [27].
[29] [28] applied to [22].
[30] the function of one explicit argument "a._@._internal._hyg.0" of type [2], returning [29].
[31] the function of one explicit argument "a._@._internal._hyg.0" of type [2], returning [30].
[32] [23] applied to [31].
[33] the function of one explicit argument "x._@.Features.3103486730._hygCtx._hyg.93" of type [5], returning [32].
[34] [16] applied to [33].
[35] the constant Prod.instWellFoundedRelation at universe levels (0, 0).
[36] [35] applied to [2].
[37] [36] applied to [2].
[38] the constant sizeOfWFRel at universe levels (1).
[39] [38] applied to [2].
[40] the constant instSizeOfNat.
[41] [39] applied to [40].
[42] [37] applied to [41].
[43] [42] applied to [41].
[44] [34] applied to [43].
[45] field number 0 (counting from 0) of the WellFoundedRelation structure [44].
[46] [10] applied to [45].
[47] the constant ack._unary._proof_1.
[48] [46] applied to [47].
[49] [45] applied to [22].
[50] [49] applied to [27].
[51] for every explicit argument "a._@._internal._hyg.0" of type [50], the type [2].
[52] for every explicit argument "y" of type [5], the type [51].
[53] for every explicit argument "x._@.Features.3103486730._hygCtx._hyg.94" of type [52], the type [2].
[54] the function of one explicit argument "_x" of type [5], returning [53].
[55] [19] applied to [54].
[56] [55] applied to [27].
[57] the constant PSigma.mk at universe levels (1, 1).
[58] [57] applied to [2].
[59] [58] applied to [4].
[60] the variable bound 2 binders out (0 = nearest).
[61] [59] applied to [60].
[62] [61] applied to [27].
[63] [49] applied to [62].
[64] for every explicit argument "a._@._internal._hyg.0" of type [63], the type [2].
[65] for every explicit argument "y" of type [5], the type [64].
[66] the constant ack.match_1 at universe levels (1).
[67] for every explicit argument "x._@.Features.3103486730._hygCtx._hyg.95" of type [65], the type [2].
[68] the function of one explicit argument "x._@.Features.3103486730._hygCtx.8.Features.3103486730._hygCtx._hyg.29" of type [2], returning [67].
[69] the function of one explicit argument "x._@.Features.3103486730._hygCtx.7.Features.3103486730._hygCtx._hyg.26" of type [2], returning [68].
[70] [66] applied to [69].
[71] [70] applied to [60].
[72] [71] applied to [27].
[73] the constant OfNat.ofNat at universe levels (0).
[74] [73] applied to [2].
[75] the natural number literal 0.
[76] [74] applied to [75].
[77] the constant instOfNatNat.
[78] [77] applied to [75].
[79] [76] applied to [78].
[80] [59] applied to [79].
[81] [80] applied to [27].
[82] [49] applied to [81].
[83] for every explicit argument "a._@._internal._hyg.0" of type [82], the type [2].
[84] for every explicit argument "y" of type [5], the type [83].
[85] the constant HAdd.hAdd at universe levels (0, 0, 0).
[86] [85] applied to [2].
[87] [86] applied to [2].
[88] [87] applied to [2].
[89] the constant instHAdd at universe levels (0).
[90] [89] applied to [2].
[91] the constant instAddNat.
[92] [90] applied to [91].
[93] [88] applied to [92].
[94] [93] applied to [27].
[95] the natural number literal 1.
[96] [74] applied to [95].
[97] [77] applied to [95].
[98] [96] applied to [97].
[99] [94] applied to [98].
[100] the function of one explicit argument "x._@.Features.3103486730._hygCtx._hyg.95" of type [84], returning [99].
[101] the function of one explicit argument "n" of type [2], returning [100].
[102] [72] applied to [101].
[103] the constant Nat.succ.
[104] [103] applied to [27].
[105] [59] applied to [104].
[106] [105] applied to [79].
[107] [49] applied to [106].
[108] for every explicit argument "a._@._internal._hyg.0" of type [107], the type [2].
[109] for every explicit argument "y" of type [5], the type [108].
[110] [59] applied to [27].
[111] [110] applied to [98].
[112] [22] applied to [111].
[113] the constant ack._unary._proof_2.
[114] [113] applied to [27].
[115] [112] applied to [114].
[116] the function of one explicit argument "x._@.Features.3103486730._hygCtx._hyg.95" of type [109], returning [115].
[117] the function of one explicit argument "m" of type [2], returning [116].
[118] [102] applied to [117].
[119] [103] applied to [60].
[120] [59] applied to [119].
[121] [120] applied to [104].
[122] [49] applied to [121].
[123] for every explicit argument "a._@._internal._hyg.0" of type [122], the type [2].
[124] for every explicit argument "y" of type [5], the type [123].
[125] [93] applied to [60].
[126] [125] applied to [98].
[127] [59] applied to [126].
[128] [127] applied to [27].
[129] [22] applied to [128].
[130] the constant ack._unary._proof_3.
[131] [130] applied to [60].
[132] [131] applied to [27].
[133] [129] applied to [132].
[134] [61] applied to [133].
[135] [22] applied to [134].
[136] the constant ack._unary._proof_5.
[137] [136] applied to [60].
[138] [137] applied to [27].
[139] [138] applied to [22].
[140] [135] applied to [139].
[141] the function of one explicit argument "x._@.Features.3103486730._hygCtx._hyg.95" of type [124], returning [140].
[142] the function of one explicit argument "n" of type [2], returning [141].
[143] the function of one explicit argument "m" of type [2], returning [142].
[144] [118] applied to [143].
[145] [144] applied to [22].
[146] the function of one explicit argument "a._@._internal._hyg.0" of type [65], returning [145].
[147] the function of one explicit argument "a._@._internal._hyg.0" of type [2], returning [146].
[148] the function of one explicit argument "a._@._internal._hyg.0" of type [2], returning [147].
[149] [56] applied to [148].
[150] [149] applied to [22].
[151] the function of one explicit argument "a._@._internal._hyg.0" of type [52], returning [150].
[152] the function of one explicit argument "_x" of type [5], returning [151].
[153] [48] applied to [152].
The value (proof or definition) of ack._unary is [153].
```

## Declaration `exists_unique_like._proof_1_1`

Axioms used: Quot.sound, propext.

```text
[1] the constant Nat.
[2] the constant Eq at universe levels (1).
[3] [2] applied to [1].
[4] the constant HAdd.hAdd at universe levels (0, 0, 0).
[5] [4] applied to [1].
[6] [5] applied to [1].
[7] [6] applied to [1].
[8] the constant instHAdd at universe levels (0).
[9] [8] applied to [1].
[10] the constant instAddNat.
[11] [9] applied to [10].
[12] [7] applied to [11].
[13] the variable bound 0 binders out (0 = nearest).
[14] [12] applied to [13].
[15] the constant OfNat.ofNat at universe levels (0).
[16] [15] applied to [1].
[17] the natural number literal 3.
[18] [16] applied to [17].
[19] the constant instOfNatNat.
[20] [19] applied to [17].
[21] [18] applied to [20].
[22] [14] applied to [21].
[23] [3] applied to [22].
[24] the natural number literal 5.
[25] [16] applied to [24].
[26] [19] applied to [24].
[27] [25] applied to [26].
[28] [23] applied to [27].
[29] the constant Not.
[30] the variable bound 1 binders out (0 = nearest).
[31] [3] applied to [30].
[32] the natural number literal 2.
[33] [16] applied to [32].
[34] [19] applied to [32].
[35] [33] applied to [34].
[36] [31] applied to [35].
[37] [29] applied to [36].
[38] the constant False.
[39] for every explicit argument "a._@._internal.0.Features.2020125379._hygCtx._hyg.50" of type [37], the type [38].
[40] for every explicit argument "h" of type [28], the type [39].
[41] for every explicit argument "y" of type [1], the type [40].
The type (statement) of exists_unique_like._proof_1_1 is [41].
[42] the constant Or.elim.
[43] the constant LT.lt at universe levels (0).
[44] [43] applied to [1].
[45] the constant instLTNat.
[46] [44] applied to [45].
[47] the variable bound 2 binders out (0 = nearest).
[48] [46] applied to [47].
[49] [48] applied to [35].
[50] [42] applied to [49].
[51] the constant GT.gt at universe levels (0).
[52] [51] applied to [1].
[53] [52] applied to [45].
[54] [53] applied to [47].
[55] [54] applied to [35].
[56] [50] applied to [55].
[57] [56] applied to [38].
[58] the constant Nat.lt_or_gt_of_ne.
[59] [58] applied to [47].
[60] [59] applied to [35].
[61] [60] applied to [13].
[62] [57] applied to [61].
[63] the constant Lean.Omega.Constraint.not_sat'_of_isImpossible.
[64] the constant Lean.Omega.Constraint.mk.
[65] the constant Option.some at universe levels (0).
[66] the constant Int.
[67] [65] applied to [66].
[68] [15] applied to [66].
[69] the natural number literal 1.
[70] [68] applied to [69].
[71] the constant instOfNat.
[72] [71] applied to [69].
[73] [70] applied to [72].
[74] [67] applied to [73].
[75] [64] applied to [74].
[76] the natural number literal 0.
[77] [68] applied to [76].
[78] [71] applied to [76].
[79] [77] applied to [78].
[80] [67] applied to [79].
[81] [75] applied to [80].
[82] [63] applied to [81].
[83] the constant of_decide_eq_true.
[84] the constant Bool.
[85] [2] applied to [84].
[86] the constant Lean.Omega.Constraint.isImpossible.
[87] [86] applied to [81].
[88] [85] applied to [87].
[89] the constant Bool.true.
[90] [88] applied to [89].
[91] [83] applied to [90].
[92] the constant instDecidableEqBool.
[93] [92] applied to [87].
[94] [93] applied to [89].
[95] [91] applied to [94].
[96] the constant id at universe levels (0).
[97] the constant Decidable.decide.
[98] [97] applied to [90].
[99] [98] applied to [94].
[100] [85] applied to [99].
[101] [100] applied to [89].
[102] [96] applied to [101].
[103] the constant Eq.refl at universe levels (1).
[104] [103] applied to [84].
[105] [104] applied to [89].
[106] [102] applied to [105].
[107] [95] applied to [106].
[108] [82] applied to [107].
[109] the constant List.cons at universe levels (0).
[110] [109] applied to [66].
[111] [110] applied to [79].
[112] the constant List.nil at universe levels (0).
[113] [112] applied to [66].
[114] [111] applied to [113].
[115] [108] applied to [114].
[116] the constant Lean.Omega.Coeffs.ofList.
[117] the constant Nat.cast at universe levels (0).
[118] [117] applied to [66].
[119] the constant instNatCastInt.
[120] [118] applied to [119].
[121] the variable bound 3 binders out (0 = nearest).
[122] [120] applied to [121].
[123] [110] applied to [122].
[124] [123] applied to [113].
[125] [116] applied to [124].
[126] [115] applied to [125].
[127] the constant Lean.Omega.tidy_sat.
[128] the constant Option.none at universe levels (0).
[129] [128] applied to [66].
[130] [75] applied to [129].
[131] [127] applied to [130].
[132] [131] applied to [114].
[133] [132] applied to [125].
[134] the constant Lean.Omega.combo_sat'.
[135] [68] applied to [32].
[136] [71] applied to [32].
[137] [135] applied to [136].
[138] [67] applied to [137].
[139] [64] applied to [138].
[140] [139] applied to [138].
[141] [134] applied to [140].
[142] the constant Neg.neg at universe levels (0).
[143] [142] applied to [66].
[144] the constant Int.instNegInt.
[145] [143] applied to [144].
[146] [145] applied to [73].
[147] [67] applied to [146].
[148] [64] applied to [147].
[149] [148] applied to [129].
[150] [141] applied to [149].
[151] [150] applied to [73].
[152] [110] applied to [73].
[153] [152] applied to [113].
[154] [151] applied to [153].
[155] [154] applied to [73].
[156] [110] applied to [146].
[157] [156] applied to [113].
[158] [155] applied to [157].
[159] [158] applied to [125].
[160] the constant Lean.Omega.Constraint.addEquality_sat.
[161] [145] applied to [137].
[162] [160] applied to [161].
[163] [162] applied to [153].
[164] [163] applied to [125].
[165] the constant Eq.trans at universe levels (1).
[166] [165] applied to [66].
[167] the constant Lean.Omega.LinearCombo.eval.
[168] the constant HSub.hSub at universe levels (0, 0, 0).
[169] the constant Lean.Omega.LinearCombo.
[170] [168] applied to [169].
[171] [170] applied to [169].
[172] [171] applied to [169].
[173] the constant instHSub at universe levels (0).
[174] [173] applied to [169].
[175] the constant Lean.Omega.LinearCombo.instSub.
[176] [174] applied to [175].
[177] [172] applied to [176].
[178] the constant Lean.Omega.LinearCombo.mk.
[179] [68] applied to [17].
[180] [71] applied to [17].
[181] [179] applied to [180].
[182] [178] applied to [181].
[183] [182] applied to [153].
[184] [177] applied to [183].
[185] [68] applied to [24].
[186] [71] applied to [24].
[187] [185] applied to [186].
[188] [178] applied to [187].
[189] [188] applied to [113].
[190] [184] applied to [189].
[191] [167] applied to [190].
[192] [191] applied to [125].
[193] [166] applied to [192].
[194] [168] applied to [66].
[195] [194] applied to [66].
[196] [195] applied to [66].
[197] [173] applied to [66].
[198] the constant Int.instSub.
[199] [197] applied to [198].
[200] [196] applied to [199].
[201] [12] applied to [121].
[202] [201] applied to [21].
[203] [120] applied to [202].
[204] [200] applied to [203].
[205] [120] applied to [27].
[206] [204] applied to [205].
[207] [193] applied to [206].
[208] [207] applied to [79].
[209] the constant Eq.symm at universe levels (1).
[210] [209] applied to [66].
[211] [210] applied to [206].
[212] [211] applied to [192].
[213] [166] applied to [206].
[214] [4] applied to [169].
[215] [214] applied to [169].
[216] [215] applied to [169].
[217] [8] applied to [169].
[218] the constant Lean.Omega.LinearCombo.instAdd.
[219] [217] applied to [218].
[220] [216] applied to [219].
[221] [178] applied to [79].
[222] [221] applied to [153].
[223] [220] applied to [222].
[224] [182] applied to [113].
[225] [223] applied to [224].
[226] [167] applied to [225].
[227] [226] applied to [125].
[228] [200] applied to [227].
[229] [167] applied to [189].
[230] [229] applied to [125].
[231] [228] applied to [230].
[232] [213] applied to [231].
[233] [232] applied to [192].
[234] the constant Lean.Omega.Int.sub_congr.
[235] [234] applied to [203].
[236] [235] applied to [227].
[237] [236] applied to [205].
[238] [237] applied to [230].
[239] [166] applied to [203].
[240] [4] applied to [66].
[241] [240] applied to [66].
[242] [241] applied to [66].
[243] [8] applied to [66].
[244] the constant Int.instAdd.
[245] [243] applied to [244].
[246] [242] applied to [245].
[247] [246] applied to [122].
[248] [120] applied to [21].
[249] [247] applied to [248].
[250] [239] applied to [249].
[251] [250] applied to [227].
[252] the constant Int.natCast_add.
[253] [252] applied to [121].
[254] [253] applied to [21].
[255] [251] applied to [254].
[256] [166] applied to [249].
[257] the constant Lean.Omega.LinearCombo.coordinate.
[258] [16] applied to [76].
[259] [19] applied to [76].
[260] [258] applied to [259].
[261] [257] applied to [260].
[262] [167] applied to [261].
[263] [262] applied to [125].
[264] [246] applied to [263].
[265] [167] applied to [224].
[266] [265] applied to [125].
[267] [264] applied to [266].
[268] [256] applied to [267].
[269] [268] applied to [227].
[270] the constant Lean.Omega.Int.add_congr.
[271] [270] applied to [122].
[272] [271] applied to [263].
[273] [272] applied to [248].
[274] [273] applied to [266].
[275] [210] applied to [263].
[276] [275] applied to [122].
[277] the constant Lean.Omega.LinearCombo.coordinate_eval_0.
[278] [277] applied to [122].
[279] [278] applied to [113].
[280] [276] applied to [279].
[281] [274] applied to [280].
[282] [2] applied to [66].
[283] [282] applied to [248].
[284] [283] applied to [266].
[285] [96] applied to [284].
[286] [103] applied to [66].
[287] [286] applied to [248].
[288] [285] applied to [287].
[289] [281] applied to [288].
[290] [269] applied to [289].
[291] [210] applied to [227].
[292] [167] applied to [222].
[293] [292] applied to [125].
[294] [246] applied to [293].
[295] [294] applied to [266].
[296] [291] applied to [295].
[297] the constant Lean.Omega.LinearCombo.add_eval.
[298] [297] applied to [222].
[299] [298] applied to [224].
[300] [299] applied to [125].
[301] [296] applied to [300].
[302] [290] applied to [301].
[303] [255] applied to [302].
[304] [238] applied to [303].
[305] [282] applied to [205].
[306] [305] applied to [230].
[307] [96] applied to [306].
[308] [286] applied to [205].
[309] [307] applied to [308].
[310] [304] applied to [309].
[311] [233] applied to [310].
[312] [210] applied to [192].
[313] [167] applied to [183].
[314] [313] applied to [125].
[315] [200] applied to [314].
[316] [315] applied to [230].
[317] [312] applied to [316].
[318] the constant Lean.Omega.LinearCombo.sub_eval.
[319] [318] applied to [183].
[320] [319] applied to [189].
[321] [320] applied to [125].
[322] [317] applied to [321].
[323] [311] applied to [322].
[324] [212] applied to [323].
[325] [208] applied to [324].
[326] the constant Int.sub_eq_zero_of_eq.
[327] [326] applied to [203].
[328] [327] applied to [205].
[329] the constant Lean.Omega.Int.ofNat_congr.
[330] [329] applied to [202].
[331] [330] applied to [27].
[332] [331] applied to [47].
[333] [328] applied to [332].
[334] [325] applied to [333].
[335] [164] applied to [334].
[336] [159] applied to [335].
[337] the constant Lean.Omega.Constraint.addInequality_sat.
[338] [337] applied to [73].
[339] [338] applied to [157].
[340] [339] applied to [125].
[341] the constant le_of_le_of_eq at universe levels (0).
[342] [341] applied to [66].
[343] [342] applied to [79].
[344] [120] applied to [35].
[345] [200] applied to [344].
[346] [247] applied to [73].
[347] [345] applied to [346].
[348] [343] applied to [347].
[349] [178] applied to [137].
[350] [349] applied to [113].
[351] [177] applied to [350].
[352] [178] applied to [73].
[353] [352] applied to [153].
[354] [351] applied to [353].
[355] [167] applied to [354].
[356] [355] applied to [125].
[357] [348] applied to [356].
[358] the constant Int.instLEInt.
[359] [357] applied to [358].
[360] the constant Int.sub_nonneg_of_le.
[361] [360] applied to [344].
[362] [361] applied to [346].
[363] the constant Int.add_one_le_of_lt.
[364] [363] applied to [122].
[365] [364] applied to [344].
[366] the constant Lean.Omega.Int.ofNat_lt_of_lt.
[367] [366] applied to [121].
[368] [367] applied to [35].
[369] [368] applied to [13].
[370] [365] applied to [369].
[371] [362] applied to [370].
[372] [359] applied to [371].
[373] [166] applied to [347].
[374] [167] applied to [350].
[375] [374] applied to [125].
[376] [200] applied to [375].
[377] [352] applied to [113].
[378] [223] applied to [377].
[379] [167] applied to [378].
[380] [379] applied to [125].
[381] [376] applied to [380].
[382] [373] applied to [381].
[383] [382] applied to [356].
[384] [234] applied to [344].
[385] [384] applied to [375].
[386] [385] applied to [346].
[387] [386] applied to [380].
[388] [282] applied to [344].
[389] [388] applied to [375].
[390] [96] applied to [389].
[391] [286] applied to [344].
[392] [390] applied to [391].
[393] [387] applied to [392].
[394] [166] applied to [346].
[395] [167] applied to [377].
[396] [395] applied to [125].
[397] [264] applied to [396].
[398] [394] applied to [397].
[399] [398] applied to [380].
[400] [272] applied to [73].
[401] [400] applied to [396].
[402] [401] applied to [280].
[403] [282] applied to [73].
[404] [403] applied to [396].
[405] [96] applied to [404].
[406] [286] applied to [73].
[407] [405] applied to [406].
[408] [402] applied to [407].
[409] [399] applied to [408].
[410] [210] applied to [380].
[411] [294] applied to [396].
[412] [410] applied to [411].
[413] [298] applied to [377].
[414] [413] applied to [125].
[415] [412] applied to [414].
[416] [409] applied to [415].
[417] [393] applied to [416].
[418] [383] applied to [417].
[419] [210] applied to [356].
[420] [167] applied to [353].
[421] [420] applied to [125].
[422] [376] applied to [421].
[423] [419] applied to [422].
[424] [318] applied to [350].
[425] [424] applied to [353].
[426] [425] applied to [125].
[427] [423] applied to [426].
[428] [418] applied to [427].
[429] [372] applied to [428].
[430] [340] applied to [429].
[431] [336] applied to [430].
[432] [133] applied to [431].
[433] [126] applied to [432].
[434] the function of one explicit argument "h₁" of type [49], returning [433].
[435] [62] applied to [434].
[436] [67] applied to [181].
[437] [64] applied to [436].
[438] [437] applied to [129].
[439] [141] applied to [438].
[440] [439] applied to [146].
[441] [440] applied to [153].
[442] [441] applied to [73].
[443] [442] applied to [153].
[444] [443] applied to [125].
[445] [444] applied to [335].
[446] [145] applied to [181].
[447] [337] applied to [446].
[448] [447] applied to [153].
[449] [448] applied to [125].
[450] [200] applied to [122].
[451] [246] applied to [344].
[452] [451] applied to [73].
[453] [450] applied to [452].
[454] [343] applied to [453].
[455] [177] applied to [222].
[456] [455] applied to [224].
[457] [167] applied to [456].
[458] [457] applied to [125].
[459] [454] applied to [458].
[460] [459] applied to [358].
[461] [360] applied to [122].
[462] [461] applied to [452].
[463] [363] applied to [344].
[464] [463] applied to [122].
[465] [366] applied to [35].
[466] [465] applied to [121].
[467] [466] applied to [13].
[468] [464] applied to [467].
[469] [462] applied to [468].
[470] [460] applied to [469].
[471] [166] applied to [453].
[472] [200] applied to [263].
[473] [472] applied to [266].
[474] [471] applied to [473].
[475] [474] applied to [458].
[476] [234] applied to [122].
[477] [476] applied to [263].
[478] [477] applied to [452].
[479] [478] applied to [266].
[480] [479] applied to [280].
[481] [282] applied to [452].
[482] [481] applied to [266].
[483] [96] applied to [482].
[484] [286] applied to [452].
[485] [483] applied to [484].
[486] [480] applied to [485].
[487] [475] applied to [486].
[488] [210] applied to [458].
[489] [200] applied to [293].
[490] [489] applied to [266].
[491] [488] applied to [490].
[492] [318] applied to [222].
[493] [492] applied to [224].
[494] [493] applied to [125].
[495] [491] applied to [494].
[496] [487] applied to [495].
[497] [470] applied to [496].
[498] [449] applied to [497].
[499] [445] applied to [498].
[500] [133] applied to [499].
[501] [126] applied to [500].
[502] the function of one explicit argument "h₂" of type [55], returning [501].
[503] [435] applied to [502].
[504] the function of one explicit argument "a._@._internal.0.Features.2020125379._hygCtx._hyg.50" of type [37], returning [503].
[505] the function of one explicit argument "h" of type [28], returning [504].
[506] the function of one explicit argument "y" of type [1], returning [505].
The value (proof or definition) of exists_unique_like._proof_1_1 is [506].
```

## Declaration `Rose.node`

Axioms used: none.

Universe parameters: u.

```text
[1] the universe Sort (u+1).
[2] the variable bound 0 binders out (0 = nearest).
[3] the constant List at universe levels (u).
[4] the constant Rose at universe levels (u).
[5] the variable bound 1 binders out (0 = nearest).
[6] [4] applied to [5].
[7] [3] applied to [6].
[8] the variable bound 2 binders out (0 = nearest).
[9] [4] applied to [8].
[10] for every explicit argument "a._@._internal._hyg.0" of type [7], the type [9].
[11] for every explicit argument "a._@._internal._hyg.0" of type [2], the type [10].
[12] for every implicit argument "α" of type [1], the type [11].
The type (statement) of Rose.node is [12].
```

## Declaration `Rose.size._proof_2`

Axioms used: Quot.sound, propext.

Universe parameters: u_1.

```text
[1] the universe Sort (u_1+1).
[2] the variable bound 0 binders out (0 = nearest).
[3] the constant List at universe levels (u_1).
[4] the constant Rose at universe levels (u_1).
[5] the variable bound 1 binders out (0 = nearest).
[6] [4] applied to [5].
[7] [3] applied to [6].
[8] the constant Subtype at universe levels ((u_1+1)).
[9] the variable bound 2 binders out (0 = nearest).
[10] [4] applied to [9].
[11] [8] applied to [10].
[12] the constant Membership.mem at universe levels (u_1, u_1).
[13] the variable bound 3 binders out (0 = nearest).
[14] [4] applied to [13].
[15] [12] applied to [14].
[16] [3] applied to [14].
[17] [15] applied to [16].
[18] the constant List.instMembership at universe levels (u_1).
[19] [18] applied to [14].
[20] [17] applied to [19].
[21] [20] applied to [5].
[22] [21] applied to [2].
[23] the function of one explicit argument "x" of type [10], returning [22].
[24] [11] applied to [23].
[25] the constant invImage at universe levels ((u_1+1), (u_1+1)).
[26] [25] applied to [14].
[27] [26] applied to [14].
[28] the function of one explicit argument "x._@.Features.1687928787._hygCtx._hyg.45" of type [14], returning [2].
[29] [27] applied to [28].
[30] the constant sizeOfWFRel at universe levels ((u_1+1)).
[31] [30] applied to [14].
[32] the constant Rose._sizeOf_inst at universe levels (u_1).
[33] [32] applied to [13].
[34] the constant instSizeOfDefault at universe levels ((u_1+1)).
[35] [34] applied to [13].
[36] [33] applied to [35].
[37] [31] applied to [36].
[38] [29] applied to [37].
[39] field number 0 (counting from 0) of the WellFoundedRelation structure [38].
[40] the constant Subtype.val at universe levels ((u_1+1)).
[41] [40] applied to [14].
[42] the variable bound 4 binders out (0 = nearest).
[43] [4] applied to [42].
[44] [12] applied to [43].
[45] [3] applied to [43].
[46] [44] applied to [45].
[47] [18] applied to [43].
[48] [46] applied to [47].
[49] [48] applied to [9].
[50] [49] applied to [2].
[51] the function of one explicit argument "x" of type [14], returning [50].
[52] [41] applied to [51].
[53] [52] applied to [2].
[54] [39] applied to [53].
[55] the constant Rose.node at universe levels (u_1).
[56] [55] applied to [13].
[57] [56] applied to [9].
[58] [57] applied to [5].
[59] [54] applied to [58].
[60] for every explicit argument "c" of type [24], the type [59].
[61] for every explicit argument "cs" of type [7], the type [60].
[62] for every explicit argument "a._@._internal.0.Features.1687928787._hygCtx._hyg.26" of type [2], the type [61].
[63] for every implicit argument "α" of type [1], the type [62].
The type (statement) of Rose.size._proof_2 is [63].
[64] the constant id at universe levels (0).
[65] [64] applied to [59].
[66] the constant LT.lt at universe levels (0).
[67] the constant Nat.
[68] [66] applied to [67].
[69] the constant instLTNat.
[70] [68] applied to [69].
[71] the constant SizeOf.sizeOf at universe levels ((u_1+1)).
[72] [71] applied to [14].
[73] [72] applied to [36].
[74] [73] applied to [53].
[75] [70] applied to [74].
[76] [71] applied to [16].
[77] the constant List._sizeOf_inst at universe levels (u_1).
[78] [77] applied to [14].
[79] [78] applied to [36].
[80] [76] applied to [79].
[81] [80] applied to [5].
[82] [75] applied to [81].
[83] the constant List.sizeOf_lt_of_mem at universe levels (u_1).
[84] [83] applied to [14].
[85] [84] applied to [53].
[86] [85] applied to [36].
[87] [86] applied to [5].
[88] the constant Subtype.property at universe levels ((u_1+1)).
[89] [88] applied to [14].
[90] [89] applied to [51].
[91] [90] applied to [2].
[92] [87] applied to [91].
[93] the constant Eq.mpr at universe levels (0).
[94] [71] applied to [43].
[95] [32] applied to [42].
[96] [34] applied to [42].
[97] [95] applied to [96].
[98] [94] applied to [97].
[99] [40] applied to [43].
[100] the variable bound 5 binders out (0 = nearest).
[101] [4] applied to [100].
[102] [12] applied to [101].
[103] [3] applied to [101].
[104] [102] applied to [103].
[105] [18] applied to [101].
[106] [104] applied to [105].
[107] [106] applied to [13].
[108] [107] applied to [2].
[109] the function of one explicit argument "x" of type [43], returning [108].
[110] [99] applied to [109].
[111] [110] applied to [5].
[112] [98] applied to [111].
[113] [70] applied to [112].
[114] [55] applied to [42].
[115] [114] applied to [13].
[116] [115] applied to [9].
[117] [98] applied to [116].
[118] [113] applied to [117].
[119] [93] applied to [118].
[120] the constant HAdd.hAdd at universe levels (0, 0, 0).
[121] [120] applied to [67].
[122] [121] applied to [67].
[123] [122] applied to [67].
[124] the constant instHAdd at universe levels (0).
[125] [124] applied to [67].
[126] the constant instAddNat.
[127] [125] applied to [126].
[128] [123] applied to [127].
[129] the constant OfNat.ofNat at universe levels (0).
[130] [129] applied to [67].
[131] the natural number literal 1.
[132] [130] applied to [131].
[133] the constant instOfNatNat.
[134] [133] applied to [131].
[135] [132] applied to [134].
[136] [128] applied to [135].
[137] [71] applied to [45].
[138] [77] applied to [43].
[139] [138] applied to [97].
[140] [137] applied to [139].
[141] [140] applied to [9].
[142] [136] applied to [141].
[143] [113] applied to [142].
[144] [119] applied to [143].
[145] the constant Eq at universe levels (1).
[146] the universe Sort 0.
[147] [145] applied to [146].
[148] [147] applied to [118].
[149] [148] applied to [143].
[150] [64] applied to [149].
[151] the constant Eq.trans at universe levels (1).
[152] [151] applied to [146].
[153] [152] applied to [118].
[154] [153] applied to [143].
[155] [154] applied to [143].
[156] the constant congrArg at universe levels (1, 1).
[157] [156] applied to [67].
[158] [157] applied to [146].
[159] [158] applied to [117].
[160] [159] applied to [142].
[161] [160] applied to [113].
[162] the constant Rose.node.sizeOf_spec at universe levels (u_1).
[163] [162] applied to [42].
[164] [163] applied to [96].
[165] [164] applied to [13].
[166] [165] applied to [9].
[167] [161] applied to [166].
[168] [155] applied to [167].
[169] the constant gt_iff_lt._simp_1 at universe levels (0).
[170] [169] applied to [67].
[171] [170] applied to [69].
[172] [171] applied to [142].
[173] [172] applied to [112].
[174] [168] applied to [173].
[175] [150] applied to [174].
[176] [144] applied to [175].
[177] the constant Decidable.byContradiction.
[178] [177] applied to [143].
[179] the constant Nat.decLt.
[180] [179] applied to [112].
[181] [180] applied to [142].
[182] [178] applied to [181].
[183] the constant Not.
[184] [183] applied to [143].
[185] [4] applied to [2].
[186] [3] applied to [185].
[187] [8] applied to [6].
[188] [12] applied to [10].
[189] [3] applied to [10].
[190] [188] applied to [189].
[191] [18] applied to [10].
[192] [190] applied to [191].
[193] [192] applied to [5].
[194] [193] applied to [2].
[195] the function of one explicit argument "x" of type [6], returning [194].
[196] [187] applied to [195].
[197] [71] applied to [10].
[198] [32] applied to [9].
[199] [34] applied to [9].
[200] [198] applied to [199].
[201] [197] applied to [200].
[202] [40] applied to [10].
[203] [20] applied to [9].
[204] [203] applied to [2].
[205] the function of one explicit argument "x" of type [10], returning [204].
[206] [202] applied to [205].
[207] [206] applied to [2].
[208] [201] applied to [207].
[209] [70] applied to [208].
[210] [71] applied to [189].
[211] [77] applied to [10].
[212] [211] applied to [200].
[213] [210] applied to [212].
[214] [213] applied to [5].
[215] [209] applied to [214].
[216] [48] applied to [13].
[217] [216] applied to [2].
[218] the function of one explicit argument "x" of type [14], returning [217].
[219] [41] applied to [218].
[220] [219] applied to [5].
[221] [73] applied to [220].
[222] [70] applied to [221].
[223] [80] applied to [9].
[224] [136] applied to [223].
[225] [222] applied to [224].
[226] [183] applied to [225].
[227] the constant Lean.Omega.Constraint.not_sat'_of_isImpossible.
[228] the constant Lean.Omega.Constraint.mk.
[229] the constant Option.some at universe levels (0).
[230] the constant Int.
[231] [229] applied to [230].
[232] [129] applied to [230].
[233] [232] applied to [131].
[234] the constant instOfNat.
[235] [234] applied to [131].
[236] [233] applied to [235].
[237] [231] applied to [236].
[238] [228] applied to [237].
[239] the constant Neg.neg at universe levels (0).
[240] [239] applied to [230].
[241] the constant Int.instNegInt.
[242] [240] applied to [241].
[243] [242] applied to [236].
[244] [231] applied to [243].
[245] [238] applied to [244].
[246] [227] applied to [245].
[247] the constant of_decide_eq_true.
[248] the constant Bool.
[249] [145] applied to [248].
[250] the constant Lean.Omega.Constraint.isImpossible.
[251] [250] applied to [245].
[252] [249] applied to [251].
[253] the constant Bool.true.
[254] [252] applied to [253].
[255] [247] applied to [254].
[256] the constant instDecidableEqBool.
[257] [256] applied to [251].
[258] [257] applied to [253].
[259] [255] applied to [258].
[260] the constant Decidable.decide.
[261] [260] applied to [254].
[262] [261] applied to [258].
[263] [249] applied to [262].
[264] [263] applied to [253].
[265] [64] applied to [264].
[266] the constant Eq.refl at universe levels (1).
[267] [266] applied to [248].
[268] [267] applied to [253].
[269] [265] applied to [268].
[270] [259] applied to [269].
[271] [246] applied to [270].
[272] the constant List.cons at universe levels (0).
[273] [272] applied to [230].
[274] [273] applied to [236].
[275] [273] applied to [243].
[276] the constant List.nil at universe levels (0).
[277] [276] applied to [230].
[278] [275] applied to [277].
[279] [274] applied to [278].
[280] [271] applied to [279].
[281] the constant Lean.Omega.Coeffs.ofList.
[282] the constant Nat.cast at universe levels (0).
[283] [282] applied to [230].
[284] the constant instNatCastInt.
[285] [283] applied to [284].
[286] [140] applied to [13].
[287] [285] applied to [286].
[288] [273] applied to [287].
[289] [106] applied to [42].
[290] [289] applied to [2].
[291] the function of one explicit argument "x" of type [43], returning [290].
[292] [99] applied to [291].
[293] [292] applied to [9].
[294] [98] applied to [293].
[295] [285] applied to [294].
[296] [273] applied to [295].
[297] [296] applied to [277].
[298] [288] applied to [297].
[299] [281] applied to [298].
[300] [280] applied to [299].
[301] the constant Lean.Omega.Constraint.combine_sat'.
[302] the constant Option.none at universe levels (0).
[303] [302] applied to [230].
[304] [228] applied to [303].
[305] [304] applied to [244].
[306] [301] applied to [305].
[307] [238] applied to [303].
[308] [306] applied to [307].
[309] [308] applied to [279].
[310] [309] applied to [299].
[311] the constant Lean.Omega.tidy_sat.
[312] [311] applied to [307].
[313] [274] applied to [277].
[314] [275] applied to [313].
[315] [312] applied to [314].
[316] [315] applied to [299].
[317] the constant Lean.Omega.Constraint.addInequality_sat.
[318] [317] applied to [243].
[319] [318] applied to [314].
[320] [319] applied to [299].
[321] the constant le_of_le_of_eq at universe levels (0).
[322] [321] applied to [230].
[323] the natural number literal 0.
[324] [232] applied to [323].
[325] [234] applied to [323].
[326] [324] applied to [325].
[327] [322] applied to [326].
[328] the constant HSub.hSub at universe levels (0, 0, 0).
[329] [328] applied to [230].
[330] [329] applied to [230].
[331] [330] applied to [230].
[332] the constant instHSub at universe levels (0).
[333] [332] applied to [230].
[334] the constant Int.instSub.
[335] [333] applied to [334].
[336] [331] applied to [335].
[337] [336] applied to [295].
[338] [136] applied to [286].
[339] [285] applied to [338].
[340] [337] applied to [339].
[341] [327] applied to [340].
[342] the constant Lean.Omega.LinearCombo.eval.
[343] the constant Lean.Omega.LinearCombo.
[344] [328] applied to [343].
[345] [344] applied to [343].
[346] [345] applied to [343].
[347] [332] applied to [343].
[348] the constant Lean.Omega.LinearCombo.instSub.
[349] [347] applied to [348].
[350] [346] applied to [349].
[351] the constant Lean.Omega.LinearCombo.mk.
[352] [351] applied to [326].
[353] [273] applied to [326].
[354] [353] applied to [313].
[355] [352] applied to [354].
[356] [350] applied to [355].
[357] [351] applied to [236].
[358] [357] applied to [313].
[359] [356] applied to [358].
[360] [342] applied to [359].
[361] [360] applied to [299].
[362] [341] applied to [361].
[363] the constant Int.instLEInt.
[364] [362] applied to [363].
[365] the constant Int.sub_nonneg_of_le.
[366] [365] applied to [295].
[367] [366] applied to [339].
[368] the constant Lean.Omega.Int.ofNat_le_of_le.
[369] [368] applied to [338].
[370] [369] applied to [294].
[371] the constant Nat.le_of_not_lt.
[372] [371] applied to [294].
[373] [372] applied to [338].
[374] [373] applied to [2].
[375] [370] applied to [374].
[376] [367] applied to [375].
[377] [364] applied to [376].
[378] [151] applied to [230].
[379] [378] applied to [340].
[380] the constant Lean.Omega.LinearCombo.coordinate.
[381] [380] applied to [135].
[382] [342] applied to [381].
[383] [382] applied to [299].
[384] [336] applied to [383].
[385] [120] applied to [343].
[386] [385] applied to [343].
[387] [386] applied to [343].
[388] [124] applied to [343].
[389] the constant Lean.Omega.LinearCombo.instAdd.
[390] [388] applied to [389].
[391] [387] applied to [390].
[392] [357] applied to [277].
[393] [391] applied to [392].
[394] [352] applied to [313].
[395] [393] applied to [394].
[396] [342] applied to [395].
[397] [396] applied to [299].
[398] [384] applied to [397].
[399] [379] applied to [398].
[400] [399] applied to [361].
[401] the constant Lean.Omega.Int.sub_congr.
[402] [401] applied to [295].
[403] [402] applied to [383].
[404] [403] applied to [339].
[405] [404] applied to [397].
[406] the constant Eq.symm at universe levels (1).
[407] [406] applied to [230].
[408] [407] applied to [383].
[409] [408] applied to [295].
[410] the constant Lean.Omega.LinearCombo.coordinate_eval_1.
[411] [410] applied to [287].
[412] [411] applied to [295].
[413] [412] applied to [277].
[414] [409] applied to [413].
[415] [405] applied to [414].
[416] [378] applied to [339].
[417] [120] applied to [230].
[418] [417] applied to [230].
[419] [418] applied to [230].
[420] [124] applied to [230].
[421] the constant Int.instAdd.
[422] [420] applied to [421].
[423] [419] applied to [422].
[424] [285] applied to [135].
[425] [423] applied to [424].
[426] [425] applied to [287].
[427] [416] applied to [426].
[428] [427] applied to [397].
[429] the constant Int.natCast_add.
[430] [429] applied to [135].
[431] [430] applied to [286].
[432] [428] applied to [431].
[433] [378] applied to [426].
[434] [342] applied to [392].
[435] [434] applied to [299].
[436] [423] applied to [435].
[437] [130] applied to [323].
[438] [133] applied to [323].
[439] [437] applied to [438].
[440] [380] applied to [439].
[441] [342] applied to [440].
[442] [441] applied to [299].
[443] [436] applied to [442].
[444] [433] applied to [443].
[445] [444] applied to [397].
[446] the constant Lean.Omega.Int.add_congr.
[447] [446] applied to [424].
[448] [447] applied to [435].
[449] [448] applied to [287].
[450] [449] applied to [442].
[451] [145] applied to [230].
[452] [451] applied to [424].
[453] [452] applied to [435].
[454] [64] applied to [453].
[455] [266] applied to [230].
[456] [455] applied to [424].
[457] [454] applied to [456].
[458] [450] applied to [457].
[459] [407] applied to [442].
[460] [459] applied to [287].
[461] the constant Lean.Omega.LinearCombo.coordinate_eval_0.
[462] [461] applied to [287].
[463] [462] applied to [297].
[464] [460] applied to [463].
[465] [458] applied to [464].
[466] [445] applied to [465].
[467] [407] applied to [397].
[468] [342] applied to [394].
[469] [468] applied to [299].
[470] [436] applied to [469].
[471] [467] applied to [470].
[472] the constant Lean.Omega.LinearCombo.add_eval.
[473] [472] applied to [392].
[474] [473] applied to [394].
[475] [474] applied to [299].
[476] [471] applied to [475].
[477] [466] applied to [476].
[478] [432] applied to [477].
[479] [415] applied to [478].
[480] [400] applied to [479].
[481] [407] applied to [361].
[482] [342] applied to [355].
[483] [482] applied to [299].
[484] [336] applied to [483].
[485] [342] applied to [358].
[486] [485] applied to [299].
[487] [484] applied to [486].
[488] [481] applied to [487].
[489] the constant Lean.Omega.LinearCombo.sub_eval.
[490] [489] applied to [355].
[491] [490] applied to [358].
[492] [491] applied to [299].
[493] [488] applied to [492].
[494] [480] applied to [493].
[495] [377] applied to [494].
[496] [320] applied to [495].
[497] [316] applied to [496].
[498] [310] applied to [497].
[499] [318] applied to [279].
[500] [499] applied to [299].
[501] [336] applied to [287].
[502] [423] applied to [295].
[503] [502] applied to [236].
[504] [501] applied to [503].
[505] [327] applied to [504].
[506] [350] applied to [394].
[507] [357] applied to [354].
[508] [506] applied to [507].
[509] [342] applied to [508].
[510] [509] applied to [299].
[511] [505] applied to [510].
[512] [511] applied to [363].
[513] [365] applied to [287].
[514] [513] applied to [503].
[515] the constant Int.add_one_le_of_lt.
[516] [515] applied to [295].
[517] [516] applied to [287].
[518] the constant Lean.Omega.Int.ofNat_lt_of_lt.
[519] [518] applied to [294].
[520] [519] applied to [286].
[521] [520] applied to [5].
[522] [517] applied to [521].
[523] [514] applied to [522].
[524] [512] applied to [523].
[525] [378] applied to [504].
[526] [336] applied to [442].
[527] [391] applied to [355].
[528] [527] applied to [392].
[529] [342] applied to [528].
[530] [529] applied to [299].
[531] [526] applied to [530].
[532] [525] applied to [531].
[533] [532] applied to [510].
[534] [401] applied to [287].
[535] [534] applied to [442].
[536] [535] applied to [503].
[537] [536] applied to [530].
[538] [537] applied to [464].
[539] [378] applied to [503].
[540] [423] applied to [383].
[541] [540] applied to [435].
[542] [539] applied to [541].
[543] [542] applied to [530].
[544] [446] applied to [295].
[545] [544] applied to [383].
[546] [545] applied to [236].
[547] [546] applied to [435].
[548] [547] applied to [414].
[549] [451] applied to [236].
[550] [549] applied to [435].
[551] [64] applied to [550].
[552] [455] applied to [236].
[553] [551] applied to [552].
[554] [548] applied to [553].
[555] [543] applied to [554].
[556] [407] applied to [530].
[557] [423] applied to [483].
[558] [557] applied to [435].
[559] [556] applied to [558].
[560] [472] applied to [355].
[561] [560] applied to [392].
[562] [561] applied to [299].
[563] [559] applied to [562].
[564] [555] applied to [563].
[565] [538] applied to [564].
[566] [533] applied to [565].
[567] [407] applied to [510].
[568] [336] applied to [469].
[569] [342] applied to [507].
[570] [569] applied to [299].
[571] [568] applied to [570].
[572] [567] applied to [571].
[573] [489] applied to [394].
[574] [573] applied to [507].
[575] [574] applied to [299].
[576] [572] applied to [575].
[577] [566] applied to [576].
[578] [524] applied to [577].
[579] [500] applied to [578].
[580] [498] applied to [579].
[581] [300] applied to [580].
[582] the function of one explicit argument "a._@._internal.0.Features.1687928787._hygCtx._hyg.72" of type [226], returning [581].
[583] the function of one explicit argument "this" of type [215], returning [582].
[584] the function of one explicit argument "c" of type [196], returning [583].
[585] the function of one explicit argument "cs" of type [186], returning [584].
[586] the function of one implicit argument "α" of type [1], returning [585].
[587] [586] applied to [100].
[588] [587] applied to [13].
[589] [588] applied to [9].
[590] [589] applied to [5].
[591] [590] applied to [2].
[592] the function of one explicit argument "a._@._internal.0.Features.1687928787._hygCtx._hyg.72" of type [184], returning [591].
[593] [182] applied to [592].
[594] [176] applied to [593].
[595] letting "this" of type [82] be [92], the term [594].
[596] [65] applied to [595].
[597] the function of one explicit argument "c" of type [24], returning [596].
[598] the function of one explicit argument "cs" of type [7], returning [597].
[599] the function of one explicit argument "a._@._internal.0.Features.1687928787._hygCtx._hyg.26" of type [2], returning [598].
[600] the function of one implicit argument "α" of type [1], returning [599].
The value (proof or definition) of Rose.size._proof_2 is [600].
```

## Declaration `Rose.size.match_1`

Axioms used: none.

Universe parameters: u_1, u_2.

```text
[1] the universe Sort (u_1+1).
[2] the constant Rose at universe levels (u_1).
[3] the variable bound 0 binders out (0 = nearest).
[4] [2] applied to [3].
[5] the universe Sort u_2.
[6] for every explicit argument "x._@.Features.1687928787._hygCtx.7.Features.1687928787._hygCtx._hyg.18" of type [4], the type [5].
[7] the variable bound 1 binders out (0 = nearest).
[8] [2] applied to [7].
[9] the variable bound 2 binders out (0 = nearest).
[10] the constant List at universe levels (u_1).
[11] the variable bound 3 binders out (0 = nearest).
[12] [2] applied to [11].
[13] [10] applied to [12].
[14] the constant Rose.node at universe levels (u_1).
[15] the variable bound 4 binders out (0 = nearest).
[16] [14] applied to [15].
[17] [16] applied to [7].
[18] [17] applied to [3].
[19] [11] applied to [18].
[20] for every explicit argument "cs" of type [13], the type [19].
[21] for every explicit argument "a._@._internal.0.Features.1687928787._hygCtx._hyg.26" of type [9], the type [20].
[22] [9] applied to [7].
[23] for every explicit argument "h_1" of type [21], the type [22].
[24] for every explicit argument "x._@.Features.1687928787._hygCtx.7.Features.1687928787._hygCtx._hyg.18" of type [8], the type [23].
[25] for every explicit argument "motive" of type [6], the type [24].
[26] for every implicit argument "α" of type [1], the type [25].
The type (statement) of Rose.size.match_1 is [26].
[27] the constant Rose.casesOn at universe levels (u_2, u_1).
[28] [27] applied to [11].
[29] [11] applied to [3].
[30] the function of one explicit argument "x" of type [12], returning [29].
[31] [28] applied to [30].
[32] [31] applied to [7].
[33] [2] applied to [15].
[34] [10] applied to [33].
[35] [22] applied to [3].
[36] the function of one explicit argument "a._@._internal.0.Features.1687928787._hygCtx._hyg.44" of type [34], returning [35].
[37] the function of one explicit argument "a._@._internal.0.Features.1687928787._hygCtx._hyg.43" of type [11], returning [36].
[38] [32] applied to [37].
[39] the function of one explicit argument "h_1" of type [21], returning [38].
[40] the function of one explicit argument "x._@.Features.1687928787._hygCtx.7.Features.1687928787._hygCtx._hyg.18" of type [8], returning [39].
[41] the function of one explicit argument "motive" of type [6], returning [40].
[42] the function of one implicit argument "α" of type [1], returning [41].
The value (proof or definition) of Rose.size.match_1 is [42].
```

## Declaration `Rose.size._proof_1`

Axioms used: none.

Universe parameters: u_1.

```text
[1] the universe Sort (u_1+1).
[2] the constant WellFounded at universe levels ((u_1+1)).
[3] the constant Rose at universe levels (u_1).
[4] the variable bound 0 binders out (0 = nearest).
[5] [3] applied to [4].
[6] [2] applied to [5].
[7] the constant invImage at universe levels ((u_1+1), (u_1+1)).
[8] [7] applied to [5].
[9] [8] applied to [5].
[10] the function of one explicit argument "x._@.Features.1687928787._hygCtx._hyg.45" of type [5], returning [4].
[11] [9] applied to [10].
[12] the constant sizeOfWFRel at universe levels ((u_1+1)).
[13] [12] applied to [5].
[14] the constant Rose._sizeOf_inst at universe levels (u_1).
[15] [14] applied to [4].
[16] the constant instSizeOfDefault at universe levels ((u_1+1)).
[17] [16] applied to [4].
[18] [15] applied to [17].
[19] [13] applied to [18].
[20] [11] applied to [19].
[21] field number 0 (counting from 0) of the WellFoundedRelation structure [20].
[22] [6] applied to [21].
[23] for every implicit argument "α" of type [1], the type [22].
The type (statement) of Rose.size._proof_1 is [23].
[24] the constant Lean.opaqueId at universe levels (0).
[25] [24] applied to [22].
[26] field number 1 (counting from 0) of the WellFoundedRelation structure [20].
[27] [25] applied to [26].
[28] the function of one implicit argument "α" of type [1], returning [27].
The value (proof or definition) of Rose.size._proof_1 is [28].
```

## Declaration `gcd'._unary`

Axioms used: none.

```text
[1] the constant PSigma at universe levels (1, 1).
[2] the constant Nat.
[3] [1] applied to [2].
[4] the function of one explicit argument "x._@.Init.Prelude.427477602._hygCtx._hyg.10" of type [2], returning [2].
[5] [3] applied to [4].
[6] for every explicit argument "_x" of type [5], the type [2].
The type (statement) of gcd'._unary is [6].
[7] the constant WellFounded.Nat.fix at universe levels (1, 1).
[8] [7] applied to [5].
[9] the function of one explicit argument "_x" of type [5], returning [2].
[10] [8] applied to [9].
[11] the constant PSigma.casesOn at universe levels (1, 1, 1).
[12] [11] applied to [2].
[13] [12] applied to [4].
[14] [13] applied to [9].
[15] the variable bound 0 binders out (0 = nearest).
[16] [14] applied to [15].
[17] the function of one explicit argument "a" of type [2], returning [15].
[18] the function of one explicit argument "a" of type [2], returning [17].
[19] [16] applied to [18].
[20] the function of one explicit argument "x._@.Features.163708582._hygCtx._hyg.37" of type [5], returning [19].
[21] [10] applied to [20].
[22] the constant InvImage at universe levels (1, 1).
[23] [22] applied to [5].
[24] [23] applied to [2].
[25] the constant LT.lt at universe levels (0).
[26] [25] applied to [2].
[27] the constant instLTNat.
[28] [26] applied to [27].
[29] the variable bound 1 binders out (0 = nearest).
[30] [28] applied to [29].
[31] [30] applied to [15].
[32] the function of one explicit argument "x2._@.Init.WF.1007480251._hygCtx._hyg.20" of type [2], returning [31].
[33] the function of one explicit argument "x1._@.Init.WF.1007480251._hygCtx._hyg.20" of type [2], returning [32].
[34] [24] applied to [33].
[35] [34] applied to [20].
[36] [35] applied to [15].
[37] [36] applied to [29].
[38] for every explicit argument "a._@._internal._hyg.0" of type [37], the type [2].
[39] for every explicit argument "y" of type [5], the type [38].
[40] for every explicit argument "x._@.Features.163708582._hygCtx._hyg.38" of type [39], the type [2].
[41] the function of one explicit argument "_x" of type [5], returning [40].
[42] [13] applied to [41].
[43] [42] applied to [29].
[44] the constant PSigma.mk at universe levels (1, 1).
[45] [44] applied to [2].
[46] [45] applied to [4].
[47] the variable bound 2 binders out (0 = nearest).
[48] [46] applied to [47].
[49] [48] applied to [29].
[50] [36] applied to [49].
[51] for every explicit argument "a._@._internal._hyg.0" of type [50], the type [2].
[52] for every explicit argument "y" of type [5], the type [51].
[53] the constant dite at universe levels (1).
[54] [53] applied to [2].
[55] the constant Eq at universe levels (1).
[56] [55] applied to [2].
[57] [56] applied to [29].
[58] the constant OfNat.ofNat at universe levels (0).
[59] [58] applied to [2].
[60] the natural number literal 0.
[61] [59] applied to [60].
[62] the constant instOfNatNat.
[63] [62] applied to [60].
[64] [61] applied to [63].
[65] [57] applied to [64].
[66] [54] applied to [65].
[67] the constant instDecidableEqNat.
[68] [67] applied to [29].
[69] [68] applied to [64].
[70] [66] applied to [69].
[71] the variable bound 3 binders out (0 = nearest).
[72] the function of one explicit argument "h" of type [65], returning [71].
[73] [70] applied to [72].
[74] the constant Not.
[75] [74] applied to [65].
[76] the constant HMod.hMod at universe levels (0, 0, 0).
[77] [76] applied to [2].
[78] [77] applied to [2].
[79] [78] applied to [2].
[80] the constant instHMod at universe levels (0).
[81] [80] applied to [2].
[82] the constant Nat.instMod.
[83] [81] applied to [82].
[84] [79] applied to [83].
[85] [84] applied to [71].
[86] [85] applied to [47].
[87] [48] applied to [86].
[88] [29] applied to [87].
[89] the constant gcd'._unary._proof_1.
[90] [89] applied to [71].
[91] [90] applied to [47].
[92] [91] applied to [15].
[93] [88] applied to [92].
[94] the function of one explicit argument "h" of type [75], returning [93].
[95] [73] applied to [94].
[96] the function of one explicit argument "a._@._internal._hyg.0" of type [52], returning [95].
[97] the function of one explicit argument "b" of type [2], returning [96].
[98] the function of one explicit argument "a" of type [2], returning [97].
[99] [43] applied to [98].
[100] [99] applied to [15].
[101] the function of one explicit argument "a._@._internal._hyg.0" of type [39], returning [100].
[102] the function of one explicit argument "_x" of type [5], returning [101].
[103] [21] applied to [102].
The value (proof or definition) of gcd'._unary is [103].
```

## Declaration `isEven.match_1`

Axioms used: none.

Universe parameters: u_1.

```text
[1] the constant Nat.
[2] the universe Sort u_1.
[3] for every explicit argument "x._@.Init.Prelude.427477602._hygCtx.10.Init.Prelude.427477602._hygCtx._hyg.21" of type [1], the type [2].
[4] the constant Unit.
[5] the variable bound 2 binders out (0 = nearest).
[6] the constant OfNat.ofNat at universe levels (0).
[7] [6] applied to [1].
[8] the natural number literal 0.
[9] [7] applied to [8].
[10] the constant instOfNatNat.
[11] [10] applied to [8].
[12] [9] applied to [11].
[13] [5] applied to [12].
[14] for every explicit argument "_" of type [4], the type [13].
[15] the variable bound 3 binders out (0 = nearest).
[16] the constant Nat.succ.
[17] the variable bound 0 binders out (0 = nearest).
[18] [16] applied to [17].
[19] [15] applied to [18].
[20] for every explicit argument "n" of type [1], the type [19].
[21] [15] applied to [5].
[22] for every explicit argument "succ" of type [20], the type [21].
[23] for every explicit argument "h_1" of type [14], the type [22].
[24] for every explicit argument "x._@.Init.Prelude.427477602._hygCtx.10.Init.Prelude.427477602._hygCtx._hyg.21" of type [1], the type [23].
[25] for every explicit argument "motive" of type [3], the type [24].
The type (statement) of isEven.match_1 is [25].
[26] the constant Nat.casesOn at universe levels (u_1).
[27] the variable bound 4 binders out (0 = nearest).
[28] [27] applied to [17].
[29] the function of one explicit argument "x" of type [1], returning [28].
[30] [26] applied to [29].
[31] [30] applied to [5].
[32] the variable bound 1 binders out (0 = nearest).
[33] the constant Unit.unit.
[34] [32] applied to [33].
[35] [31] applied to [34].
[36] [32] applied to [17].
[37] the function of one explicit argument "n._@.Init.Prelude.427477602._hygCtx._hyg.38" of type [1], returning [36].
[38] [35] applied to [37].
[39] the function of one explicit argument "h_2" of type [20], returning [38].
[40] the function of one explicit argument "h_1" of type [14], returning [39].
[41] the function of one explicit argument "x._@.Init.Prelude.427477602._hygCtx.10.Init.Prelude.427477602._hygCtx._hyg.21" of type [1], returning [40].
[42] the function of one explicit argument "motive" of type [3], returning [41].
The value (proof or definition) of isEven.match_1 is [42].
```

## Declaration `Z2.flip._proof_1`

Axioms used: Quot.sound, propext.

```text
[1] the constant Nat.
[2] the constant Eq at universe levels (1).
[3] [2] applied to [1].
[4] the constant HMod.hMod at universe levels (0, 0, 0).
[5] [4] applied to [1].
[6] [5] applied to [1].
[7] [6] applied to [1].
[8] the constant instHMod at universe levels (0).
[9] [8] applied to [1].
[10] the constant Nat.instMod.
[11] [9] applied to [10].
[12] [7] applied to [11].
[13] the variable bound 1 binders out (0 = nearest).
[14] [12] applied to [13].
[15] the constant OfNat.ofNat at universe levels (0).
[16] [15] applied to [1].
[17] the natural number literal 2.
[18] [16] applied to [17].
[19] the constant instOfNatNat.
[20] [19] applied to [17].
[21] [18] applied to [20].
[22] [14] applied to [21].
[23] [3] applied to [22].
[24] the variable bound 0 binders out (0 = nearest).
[25] [12] applied to [24].
[26] [25] applied to [21].
[27] [23] applied to [26].
[28] the constant Not.
[29] the constant HAdd.hAdd at universe levels (0, 0, 0).
[30] [29] applied to [1].
[31] [30] applied to [1].
[32] [31] applied to [1].
[33] the constant instHAdd at universe levels (0).
[34] [33] applied to [1].
[35] the constant instAddNat.
[36] [34] applied to [35].
[37] [32] applied to [36].
[38] the variable bound 2 binders out (0 = nearest).
[39] [37] applied to [38].
[40] the natural number literal 1.
[41] [16] applied to [40].
[42] [19] applied to [40].
[43] [41] applied to [42].
[44] [39] applied to [43].
[45] [12] applied to [44].
[46] [45] applied to [21].
[47] [3] applied to [46].
[48] [37] applied to [13].
[49] [48] applied to [43].
[50] [12] applied to [49].
[51] [50] applied to [21].
[52] [47] applied to [51].
[53] [28] applied to [52].
[54] the constant False.
[55] for every explicit argument "a._@._internal.0.Features.1073836311._hygCtx._hyg.65" of type [53], the type [54].
[56] for every explicit argument "h" of type [27], the type [55].
[57] for every explicit argument "b" of type [1], the type [56].
[58] for every explicit argument "a" of type [1], the type [57].
The type (statement) of Z2.flip._proof_1 is [58].
[59] the constant Or.elim.
[60] the constant LT.lt at universe levels (0).
[61] [60] applied to [1].
[62] the constant instLTNat.
[63] [61] applied to [62].
[64] the variable bound 3 binders out (0 = nearest).
[65] [37] applied to [64].
[66] [65] applied to [43].
[67] [12] applied to [66].
[68] [67] applied to [21].
[69] [63] applied to [68].
[70] [69] applied to [46].
[71] [59] applied to [70].
[72] the constant GT.gt at universe levels (0).
[73] [72] applied to [1].
[74] [73] applied to [62].
[75] [74] applied to [68].
[76] [75] applied to [46].
[77] [71] applied to [76].
[78] [77] applied to [54].
[79] the constant Nat.lt_or_gt_of_ne.
[80] [79] applied to [68].
[81] [80] applied to [46].
[82] [81] applied to [24].
[83] [78] applied to [82].
[84] the constant Lean.Omega.Constraint.not_sat'_of_isImpossible.
[85] the constant Lean.Omega.Constraint.mk.
[86] the constant Option.some at universe levels (0).
[87] the constant Int.
[88] [86] applied to [87].
[89] [15] applied to [87].
[90] the natural number literal 0.
[91] [89] applied to [90].
[92] the constant instOfNat.
[93] [92] applied to [90].
[94] [91] applied to [93].
[95] [88] applied to [94].
[96] [85] applied to [95].
[97] the constant Neg.neg at universe levels (0).
[98] [97] applied to [87].
[99] the constant Int.instNegInt.
[100] [98] applied to [99].
[101] [89] applied to [40].
[102] [92] applied to [40].
[103] [101] applied to [102].
[104] [100] applied to [103].
[105] [88] applied to [104].
[106] [96] applied to [105].
[107] [84] applied to [106].
[108] the constant of_decide_eq_true.
[109] the constant Bool.
[110] [2] applied to [109].
[111] the constant Lean.Omega.Constraint.isImpossible.
[112] [111] applied to [106].
[113] [110] applied to [112].
[114] the constant Bool.true.
[115] [113] applied to [114].
[116] [108] applied to [115].
[117] the constant instDecidableEqBool.
[118] [117] applied to [112].
[119] [118] applied to [114].
[120] [116] applied to [119].
[121] the constant id at universe levels (0).
[122] the constant Decidable.decide.
[123] [122] applied to [115].
[124] [123] applied to [119].
[125] [110] applied to [124].
[126] [125] applied to [114].
[127] [121] applied to [126].
[128] the constant Eq.refl at universe levels (1).
[129] [128] applied to [109].
[130] [129] applied to [114].
[131] [127] applied to [130].
[132] [120] applied to [131].
[133] [107] applied to [132].
[134] the constant List.cons at universe levels (0).
[135] [134] applied to [87].
[136] [135] applied to [94].
[137] [135] applied to [103].
[138] [135] applied to [104].
[139] the constant List.nil at universe levels (0).
[140] [139] applied to [87].
[141] [138] applied to [140].
[142] [137] applied to [141].
[143] [138] applied to [142].
[144] [136] applied to [143].
[145] [137] applied to [144].
[146] [136] applied to [145].
[147] [133] applied to [146].
[148] the constant Lean.Omega.Coeffs.ofList.
[149] the constant Nat.cast at universe levels (0).
[150] [149] applied to [87].
[151] the constant instNatCastInt.
[152] [150] applied to [151].
[153] the variable bound 4 binders out (0 = nearest).
[154] [152] applied to [153].
[155] [135] applied to [154].
[156] the constant HDiv.hDiv at universe levels (0, 0, 0).
[157] [156] applied to [87].
[158] [157] applied to [87].
[159] [158] applied to [87].
[160] the constant instHDiv at universe levels (0).
[161] [160] applied to [87].
[162] the constant Int.instDiv.
[163] [161] applied to [162].
[164] [159] applied to [163].
[165] [164] applied to [154].
[166] [89] applied to [17].
[167] [92] applied to [17].
[168] [166] applied to [167].
[169] [165] applied to [168].
[170] [135] applied to [169].
[171] [152] applied to [64].
[172] [135] applied to [171].
[173] [164] applied to [171].
[174] [173] applied to [168].
[175] [135] applied to [174].
[176] [152] applied to [66].
[177] [164] applied to [176].
[178] [177] applied to [168].
[179] [135] applied to [178].
[180] [37] applied to [153].
[181] [180] applied to [43].
[182] [152] applied to [181].
[183] [164] applied to [182].
[184] [183] applied to [168].
[185] [135] applied to [184].
[186] [185] applied to [140].
[187] [179] applied to [186].
[188] [175] applied to [187].
[189] [172] applied to [188].
[190] [170] applied to [189].
[191] [155] applied to [190].
[192] [148] applied to [191].
[193] [147] applied to [192].
[194] the constant Lean.Omega.Constraint.combine_sat'.
[195] [96] applied to [95].
[196] [194] applied to [195].
[197] the constant Option.none at universe levels (0).
[198] [197] applied to [87].
[199] [85] applied to [198].
[200] [199] applied to [105].
[201] [196] applied to [200].
[202] [201] applied to [146].
[203] [202] applied to [192].
[204] the constant Lean.Omega.tidy_sat.
[205] [85] applied to [105].
[206] [88] applied to [103].
[207] [205] applied to [206].
[208] [204] applied to [207].
[209] [135] applied to [168].
[210] [100] applied to [168].
[211] [135] applied to [210].
[212] [211] applied to [140].
[213] [209] applied to [212].
[214] [211] applied to [213].
[215] [136] applied to [214].
[216] [209] applied to [215].
[217] [136] applied to [216].
[218] [208] applied to [217].
[219] [218] applied to [192].
[220] the constant Lean.Omega.combo_sat'.
[221] [205] applied to [95].
[222] [220] applied to [221].
[223] [222] applied to [221].
[224] [223] applied to [103].
[225] [136] applied to [212].
[226] [211] applied to [225].
[227] [137] applied to [226].
[228] [209] applied to [227].
[229] [136] applied to [228].
[230] [224] applied to [229].
[231] [230] applied to [104].
[232] [137] applied to [225].
[233] [136] applied to [232].
[234] [136] applied to [233].
[235] [231] applied to [234].
[236] [235] applied to [192].
[237] [199] applied to [95].
[238] [194] applied to [237].
[239] [205] applied to [198].
[240] [238] applied to [239].
[241] [240] applied to [229].
[242] [241] applied to [192].
[243] [96] applied to [198].
[244] [204] applied to [243].
[245] [209] applied to [140].
[246] [136] applied to [245].
[247] [209] applied to [246].
[248] [138] applied to [247].
[249] [211] applied to [248].
[250] [136] applied to [249].
[251] [244] applied to [250].
[252] [251] applied to [192].
[253] [220] applied to [195].
[254] [253] applied to [243].
[255] [254] applied to [103].
[256] [138] applied to [245].
[257] [211] applied to [256].
[258] [137] applied to [257].
[259] [255] applied to [258].
[260] [259] applied to [103].
[261] [136] applied to [246].
[262] [136] applied to [261].
[263] [136] applied to [262].
[264] [138] applied to [263].
[265] [260] applied to [264].
[266] [265] applied to [192].
[267] the constant Lean.Omega.Constraint.addEquality_sat.
[268] [267] applied to [94].
[269] [268] applied to [258].
[270] [269] applied to [192].
[271] the constant Eq.trans at universe levels (1).
[272] [271] applied to [87].
[273] the constant Lean.Omega.LinearCombo.eval.
[274] the constant HSub.hSub at universe levels (0, 0, 0).
[275] the constant Lean.Omega.LinearCombo.
[276] [274] applied to [275].
[277] [276] applied to [275].
[278] [277] applied to [275].
[279] the constant instHSub at universe levels (0).
[280] [279] applied to [275].
[281] the constant Lean.Omega.LinearCombo.instSub.
[282] [280] applied to [281].
[283] [278] applied to [282].
[284] the constant Lean.Omega.LinearCombo.mk.
[285] [284] applied to [94].
[286] [137] applied to [212].
[287] [285] applied to [286].
[288] [283] applied to [287].
[289] [136] applied to [286].
[290] [136] applied to [289].
[291] [285] applied to [290].
[292] [288] applied to [291].
[293] [273] applied to [292].
[294] [293] applied to [192].
[295] [272] applied to [294].
[296] [274] applied to [87].
[297] [296] applied to [87].
[298] [297] applied to [87].
[299] [279] applied to [87].
[300] the constant Int.instSub.
[301] [299] applied to [300].
[302] [298] applied to [301].
[303] [12] applied to [153].
[304] [303] applied to [21].
[305] [152] applied to [304].
[306] [302] applied to [305].
[307] [12] applied to [64].
[308] [307] applied to [21].
[309] [152] applied to [308].
[310] [306] applied to [309].
[311] [295] applied to [310].
[312] [311] applied to [94].
[313] the constant Eq.symm at universe levels (1).
[314] [313] applied to [87].
[315] [314] applied to [310].
[316] [315] applied to [294].
[317] [272] applied to [310].
[318] [137] applied to [140].
[319] [285] applied to [318].
[320] [283] applied to [319].
[321] [285] applied to [246].
[322] [320] applied to [321].
[323] [273] applied to [322].
[324] [323] applied to [192].
[325] [302] applied to [324].
[326] [136] applied to [318].
[327] [136] applied to [326].
[328] [285] applied to [327].
[329] [283] applied to [328].
[330] [285] applied to [262].
[331] [329] applied to [330].
[332] [273] applied to [331].
[333] [332] applied to [192].
[334] [325] applied to [333].
[335] [317] applied to [334].
[336] [335] applied to [294].
[337] the constant Lean.Omega.Int.sub_congr.
[338] [337] applied to [305].
[339] [338] applied to [324].
[340] [339] applied to [309].
[341] [340] applied to [333].
[342] [272] applied to [305].
[343] [4] applied to [87].
[344] [343] applied to [87].
[345] [344] applied to [87].
[346] [8] applied to [87].
[347] the constant Int.instMod.
[348] [346] applied to [347].
[349] [345] applied to [348].
[350] [349] applied to [154].
[351] [152] applied to [21].
[352] [350] applied to [351].
[353] [342] applied to [352].
[354] [353] applied to [324].
[355] the constant Int.natCast_emod.
[356] [355] applied to [153].
[357] [356] applied to [21].
[358] [354] applied to [357].
[359] [350] applied to [168].
[360] [272] applied to [359].
[361] [302] applied to [154].
[362] the constant HMul.hMul at universe levels (0, 0, 0).
[363] [362] applied to [87].
[364] [363] applied to [87].
[365] [364] applied to [87].
[366] the constant instHMul at universe levels (0).
[367] [366] applied to [87].
[368] the constant Int.instMul.
[369] [367] applied to [368].
[370] [365] applied to [369].
[371] [370] applied to [168].
[372] [371] applied to [169].
[373] [361] applied to [372].
[374] [360] applied to [373].
[375] [374] applied to [324].
[376] the constant Int.emod_def.
[377] [376] applied to [154].
[378] [377] applied to [168].
[379] [375] applied to [378].
[380] [272] applied to [373].
[381] the constant Lean.Omega.LinearCombo.coordinate.
[382] [16] applied to [90].
[383] [19] applied to [90].
[384] [382] applied to [383].
[385] [381] applied to [384].
[386] [273] applied to [385].
[387] [386] applied to [192].
[388] [302] applied to [387].
[389] the constant Lean.Omega.LinearCombo.mul.
[390] [284] applied to [168].
[391] [390] applied to [140].
[392] [389] applied to [391].
[393] [285] applied to [326].
[394] [392] applied to [393].
[395] [273] applied to [394].
[396] [395] applied to [192].
[397] [388] applied to [396].
[398] [380] applied to [397].
[399] [398] applied to [324].
[400] [337] applied to [154].
[401] [400] applied to [387].
[402] [401] applied to [372].
[403] [402] applied to [396].
[404] [314] applied to [387].
[405] [404] applied to [154].
[406] the constant Lean.Omega.LinearCombo.coordinate_eval_0.
[407] [406] applied to [154].
[408] [407] applied to [190].
[409] [405] applied to [408].
[410] [403] applied to [409].
[411] [272] applied to [372].
[412] [273] applied to [391].
[413] [412] applied to [192].
[414] [370] applied to [413].
[415] [381] applied to [43].
[416] [273] applied to [415].
[417] [416] applied to [192].
[418] [414] applied to [417].
[419] [411] applied to [418].
[420] [419] applied to [396].
[421] the constant Lean.Omega.Int.mul_congr.
[422] [421] applied to [168].
[423] [422] applied to [413].
[424] [423] applied to [169].
[425] [424] applied to [417].
[426] [2] applied to [87].
[427] [426] applied to [168].
[428] [427] applied to [413].
[429] [121] applied to [428].
[430] [128] applied to [87].
[431] [430] applied to [168].
[432] [429] applied to [431].
[433] [425] applied to [432].
[434] [314] applied to [417].
[435] [434] applied to [169].
[436] the constant Lean.Omega.LinearCombo.coordinate_eval_1.
[437] [436] applied to [154].
[438] [437] applied to [169].
[439] [438] applied to [189].
[440] [435] applied to [439].
[441] [433] applied to [440].
[442] [420] applied to [441].
[443] [314] applied to [396].
[444] [273] applied to [393].
[445] [444] applied to [192].
[446] [414] applied to [445].
[447] [443] applied to [446].
[448] the constant Lean.Omega.LinearCombo.mul_eval.
[449] [448] applied to [391].
[450] [449] applied to [393].
[451] [450] applied to [192].
[452] the constant Or.
[453] the constant Lean.Omega.Coeffs.isZero.
[454] [453] applied to [140].
[455] [452] applied to [454].
[456] [453] applied to [326].
[457] [455] applied to [456].
[458] [108] applied to [457].
[459] the constant instDecidableOr.
[460] [459] applied to [454].
[461] [460] applied to [456].
[462] the constant List.decidableBAll at universe levels (0).
[463] [462] applied to [87].
[464] [426] applied to [24].
[465] [464] applied to [94].
[466] the function of one explicit argument "_a" of type [87], returning [465].
[467] [463] applied to [466].
[468] the constant Int.instDecidableEq.
[469] [468] applied to [24].
[470] [469] applied to [94].
[471] the function of one explicit argument "a" of type [87], returning [470].
[472] [467] applied to [471].
[473] [472] applied to [140].
[474] [461] applied to [473].
[475] [472] applied to [326].
[476] [474] applied to [475].
[477] [458] applied to [476].
[478] [122] applied to [457].
[479] [478] applied to [476].
[480] [110] applied to [479].
[481] [480] applied to [114].
[482] [121] applied to [481].
[483] [482] applied to [130].
[484] [477] applied to [483].
[485] [451] applied to [484].
[486] [447] applied to [485].
[487] [442] applied to [486].
[488] [410] applied to [487].
[489] [399] applied to [488].
[490] [314] applied to [324].
[491] [273] applied to [319].
[492] [491] applied to [192].
[493] [302] applied to [492].
[494] [273] applied to [321].
[495] [494] applied to [192].
[496] [493] applied to [495].
[497] [490] applied to [496].
[498] the constant Lean.Omega.LinearCombo.sub_eval.
[499] [498] applied to [319].
[500] [499] applied to [321].
[501] [500] applied to [192].
[502] [497] applied to [501].
[503] [489] applied to [502].
[504] [379] applied to [503].
[505] [358] applied to [504].
[506] [341] applied to [505].
[507] [272] applied to [309].
[508] [349] applied to [171].
[509] [508] applied to [351].
[510] [507] applied to [509].
[511] [510] applied to [333].
[512] [355] applied to [64].
[513] [512] applied to [21].
[514] [511] applied to [513].
[515] [508] applied to [168].
[516] [272] applied to [515].
[517] [302] applied to [171].
[518] [371] applied to [174].
[519] [517] applied to [518].
[520] [516] applied to [519].
[521] [520] applied to [333].
[522] [376] applied to [171].
[523] [522] applied to [168].
[524] [521] applied to [523].
[525] [272] applied to [519].
[526] [381] applied to [21].
[527] [273] applied to [526].
[528] [527] applied to [192].
[529] [302] applied to [528].
[530] [136] applied to [327].
[531] [285] applied to [530].
[532] [392] applied to [531].
[533] [273] applied to [532].
[534] [533] applied to [192].
[535] [529] applied to [534].
[536] [525] applied to [535].
[537] [536] applied to [333].
[538] [337] applied to [171].
[539] [538] applied to [528].
[540] [539] applied to [518].
[541] [540] applied to [534].
[542] [314] applied to [528].
[543] [542] applied to [171].
[544] the constant Lean.Omega.LinearCombo.coordinate_eval_2.
[545] [544] applied to [154].
[546] [545] applied to [169].
[547] [546] applied to [171].
[548] [547] applied to [188].
[549] [543] applied to [548].
[550] [541] applied to [549].
[551] [272] applied to [518].
[552] the natural number literal 3.
[553] [16] applied to [552].
[554] [19] applied to [552].
[555] [553] applied to [554].
[556] [381] applied to [555].
[557] [273] applied to [556].
[558] [557] applied to [192].
[559] [414] applied to [558].
[560] [551] applied to [559].
[561] [560] applied to [534].
[562] [423] applied to [174].
[563] [562] applied to [558].
[564] [563] applied to [432].
[565] [314] applied to [558].
[566] [565] applied to [174].
[567] the constant Lean.Omega.LinearCombo.coordinate_eval_3.
[568] [567] applied to [154].
[569] [568] applied to [169].
[570] [569] applied to [171].
[571] [570] applied to [174].
[572] [571] applied to [187].
[573] [566] applied to [572].
[574] [564] applied to [573].
[575] [561] applied to [574].
[576] [314] applied to [534].
[577] [273] applied to [531].
[578] [577] applied to [192].
[579] [414] applied to [578].
[580] [576] applied to [579].
[581] [449] applied to [531].
[582] [581] applied to [192].
[583] [453] applied to [530].
[584] [455] applied to [583].
[585] [108] applied to [584].
[586] [460] applied to [583].
[587] [586] applied to [473].
[588] [472] applied to [530].
[589] [587] applied to [588].
[590] [585] applied to [589].
[591] [122] applied to [584].
[592] [591] applied to [589].
[593] [110] applied to [592].
[594] [593] applied to [114].
[595] [121] applied to [594].
[596] [595] applied to [130].
[597] [590] applied to [596].
[598] [582] applied to [597].
[599] [580] applied to [598].
[600] [575] applied to [599].
[601] [550] applied to [600].
[602] [537] applied to [601].
[603] [314] applied to [333].
[604] [273] applied to [328].
[605] [604] applied to [192].
[606] [302] applied to [605].
[607] [273] applied to [330].
[608] [607] applied to [192].
[609] [606] applied to [608].
[610] [603] applied to [609].
[611] [498] applied to [328].
[612] [611] applied to [330].
[613] [612] applied to [192].
[614] [610] applied to [613].
[615] [602] applied to [614].
[616] [524] applied to [615].
[617] [514] applied to [616].
[618] [506] applied to [617].
[619] [336] applied to [618].
[620] [314] applied to [294].
[621] [273] applied to [287].
[622] [621] applied to [192].
[623] [302] applied to [622].
[624] [273] applied to [291].
[625] [624] applied to [192].
[626] [623] applied to [625].
[627] [620] applied to [626].
[628] [498] applied to [287].
[629] [628] applied to [291].
[630] [629] applied to [192].
[631] [627] applied to [630].
[632] [619] applied to [631].
[633] [316] applied to [632].
[634] [312] applied to [633].
[635] the constant Int.sub_eq_zero_of_eq.
[636] [635] applied to [305].
[637] [636] applied to [309].
[638] the constant Lean.Omega.Int.ofNat_congr.
[639] [638] applied to [304].
[640] [639] applied to [308].
[641] [640] applied to [38].
[642] [637] applied to [641].
[643] [634] applied to [642].
[644] [270] applied to [643].
[645] [266] applied to [644].
[646] the constant Lean.Omega.Constraint.addInequality_sat.
[647] [646] applied to [94].
[648] [647] applied to [264].
[649] [648] applied to [192].
[650] the constant le_of_le_of_eq at universe levels (0).
[651] [650] applied to [87].
[652] [651] applied to [94].
[653] [29] applied to [87].
[654] [653] applied to [87].
[655] [654] applied to [87].
[656] [33] applied to [87].
[657] the constant Int.instAdd.
[658] [656] applied to [657].
[659] [655] applied to [658].
[660] [371] applied to [184].
[661] [659] applied to [660].
[662] [661] applied to [168].
[663] [302] applied to [662].
[664] [659] applied to [182].
[665] [664] applied to [103].
[666] [663] applied to [665].
[667] [652] applied to [666].
[668] [136] applied to [263].
[669] [390] applied to [668].
[670] [283] applied to [669].
[671] [390] applied to [318].
[672] [670] applied to [671].
[673] [273] applied to [672].
[674] [673] applied to [192].
[675] [667] applied to [674].
[676] the constant Int.instLEInt.
[677] [675] applied to [676].
[678] the constant Int.sub_nonneg_of_le.
[679] [678] applied to [662].
[680] [679] applied to [665].
[681] the constant Int.add_one_le_of_lt.
[682] [681] applied to [182].
[683] [682] applied to [662].
[684] the constant Int.lt_mul_ediv_self_add.
[685] [684] applied to [182].
[686] [685] applied to [168].
[687] [60] applied to [87].
[688] the constant Int.instLTInt.
[689] [687] applied to [688].
[690] [689] applied to [94].
[691] [690] applied to [168].
[692] [108] applied to [691].
[693] the constant Int.decLt.
[694] [693] applied to [94].
[695] [694] applied to [168].
[696] [692] applied to [695].
[697] [122] applied to [691].
[698] [697] applied to [695].
[699] [110] applied to [698].
[700] [699] applied to [114].
[701] [121] applied to [700].
[702] [701] applied to [130].
[703] [696] applied to [702].
[704] [686] applied to [703].
[705] [683] applied to [704].
[706] [680] applied to [705].
[707] [677] applied to [706].
[708] [272] applied to [666].
[709] [29] applied to [275].
[710] [709] applied to [275].
[711] [710] applied to [275].
[712] [33] applied to [275].
[713] the constant Lean.Omega.LinearCombo.instAdd.
[714] [712] applied to [713].
[715] [711] applied to [714].
[716] [285] applied to [668].
[717] [715] applied to [716].
[718] [717] applied to [391].
[719] [273] applied to [718].
[720] [719] applied to [192].
[721] [302] applied to [720].
[722] [284] applied to [103].
[723] [722] applied to [318].
[724] [715] applied to [723].
[725] [722] applied to [140].
[726] [724] applied to [725].
[727] [273] applied to [726].
[728] [727] applied to [192].
[729] [721] applied to [728].
[730] [708] applied to [729].
[731] [730] applied to [674].
[732] [337] applied to [662].
[733] [732] applied to [720].
[734] [733] applied to [665].
[735] [734] applied to [728].
[736] [272] applied to [662].
[737] [136] applied to [530].
[738] [136] applied to [737].
[739] [285] applied to [738].
[740] [392] applied to [739].
[741] [273] applied to [740].
[742] [741] applied to [192].
[743] [659] applied to [742].
[744] [743] applied to [413].
[745] [736] applied to [744].
[746] [745] applied to [720].
[747] the constant Lean.Omega.Int.add_congr.
[748] [747] applied to [660].
[749] [748] applied to [742].
[750] [749] applied to [168].
[751] [750] applied to [413].
[752] [272] applied to [660].
[753] the natural number literal 5.
[754] [16] applied to [753].
[755] [19] applied to [753].
[756] [754] applied to [755].
[757] [381] applied to [756].
[758] [273] applied to [757].
[759] [758] applied to [192].
[760] [414] applied to [759].
[761] [752] applied to [760].
[762] [761] applied to [742].
[763] [423] applied to [184].
[764] [763] applied to [759].
[765] [764] applied to [432].
[766] [314] applied to [759].
[767] [766] applied to [184].
[768] the constant Lean.Omega.LinearCombo.coordinate_eval_5.
[769] [768] applied to [154].
[770] [769] applied to [169].
[771] [770] applied to [171].
[772] [771] applied to [174].
[773] [772] applied to [178].
[774] [773] applied to [184].
[775] [774] applied to [140].
[776] [767] applied to [775].
[777] [765] applied to [776].
[778] [762] applied to [777].
[779] [314] applied to [742].
[780] [273] applied to [739].
[781] [780] applied to [192].
[782] [414] applied to [781].
[783] [779] applied to [782].
[784] [449] applied to [739].
[785] [784] applied to [192].
[786] [453] applied to [738].
[787] [455] applied to [786].
[788] [108] applied to [787].
[789] [460] applied to [786].
[790] [789] applied to [473].
[791] [472] applied to [738].
[792] [790] applied to [791].
[793] [788] applied to [792].
[794] [122] applied to [787].
[795] [794] applied to [792].
[796] [110] applied to [795].
[797] [796] applied to [114].
[798] [121] applied to [797].
[799] [798] applied to [130].
[800] [793] applied to [799].
[801] [785] applied to [800].
[802] [783] applied to [801].
[803] [778] applied to [802].
[804] [751] applied to [803].
[805] [804] applied to [432].
[806] [746] applied to [805].
[807] [314] applied to [720].
[808] [273] applied to [716].
[809] [808] applied to [192].
[810] [659] applied to [809].
[811] [810] applied to [413].
[812] [807] applied to [811].
[813] the constant Lean.Omega.LinearCombo.add_eval.
[814] [813] applied to [716].
[815] [814] applied to [391].
[816] [815] applied to [192].
[817] [812] applied to [816].
[818] [806] applied to [817].
[819] [735] applied to [818].
[820] [272] applied to [665].
[821] [715] applied to [319].
[822] [821] applied to [725].
[823] [273] applied to [822].
[824] [823] applied to [192].
[825] [659] applied to [824].
[826] [273] applied to [725].
[827] [826] applied to [192].
[828] [825] applied to [827].
[829] [820] applied to [828].
[830] [829] applied to [728].
[831] [747] applied to [182].
[832] [831] applied to [824].
[833] [832] applied to [103].
[834] [833] applied to [827].
[835] [272] applied to [182].
[836] [659] applied to [154].
[837] [152] applied to [43].
[838] [836] applied to [837].
[839] [835] applied to [838].
[840] [839] applied to [824].
[841] the constant Int.natCast_add.
[842] [841] applied to [153].
[843] [842] applied to [43].
[844] [840] applied to [843].
[845] [272] applied to [838].
[846] [659] applied to [387].
[847] [846] applied to [827].
[848] [845] applied to [847].
[849] [848] applied to [824].
[850] [747] applied to [154].
[851] [850] applied to [387].
[852] [851] applied to [837].
[853] [852] applied to [827].
[854] [853] applied to [409].
[855] [426] applied to [837].
[856] [855] applied to [827].
[857] [121] applied to [856].
[858] [430] applied to [837].
[859] [857] applied to [858].
[860] [854] applied to [859].
[861] [849] applied to [860].
[862] [314] applied to [824].
[863] [659] applied to [492].
[864] [863] applied to [827].
[865] [862] applied to [864].
[866] [813] applied to [319].
[867] [866] applied to [725].
[868] [867] applied to [192].
[869] [865] applied to [868].
[870] [861] applied to [869].
[871] [844] applied to [870].
[872] [834] applied to [871].
[873] [426] applied to [103].
[874] [873] applied to [827].
[875] [121] applied to [874].
[876] [430] applied to [103].
[877] [875] applied to [876].
[878] [872] applied to [877].
[879] [830] applied to [878].
[880] [314] applied to [728].
[881] [273] applied to [723].
[882] [881] applied to [192].
[883] [659] applied to [882].
[884] [883] applied to [827].
[885] [880] applied to [884].
[886] [813] applied to [723].
[887] [886] applied to [725].
[888] [887] applied to [192].
[889] [885] applied to [888].
[890] [879] applied to [889].
[891] [819] applied to [890].
[892] [731] applied to [891].
[893] [314] applied to [674].
[894] [273] applied to [669].
[895] [894] applied to [192].
[896] [302] applied to [895].
[897] [273] applied to [671].
[898] [897] applied to [192].
[899] [896] applied to [898].
[900] [893] applied to [899].
[901] [498] applied to [669].
[902] [901] applied to [671].
[903] [902] applied to [192].
[904] [900] applied to [903].
[905] [892] applied to [904].
[906] [707] applied to [905].
[907] [649] applied to [906].
[908] [645] applied to [907].
[909] [252] applied to [908].
[910] [242] applied to [909].
[911] [253] applied to [239].
[912] [911] applied to [104].
[913] [912] applied to [258].
[914] [913] applied to [103].
[915] [136] applied to [225].
[916] [136] applied to [915].
[917] [136] applied to [916].
[918] [137] applied to [917].
[919] [914] applied to [918].
[920] [919] applied to [192].
[921] [920] applied to [644].
[922] [646] applied to [103].
[923] [922] applied to [918].
[924] [923] applied to [192].
[925] [302] applied to [182].
[926] [925] applied to [660].
[927] [652] applied to [926].
[928] [283] applied to [723].
[929] [928] applied to [716].
[930] [273] applied to [929].
[931] [930] applied to [192].
[932] [927] applied to [931].
[933] [932] applied to [676].
[934] [678] applied to [182].
[935] [934] applied to [660].
[936] the constant Int.mul_ediv_self_le.
[937] [936] applied to [182].
[938] [937] applied to [168].
[939] the constant Ne at universe levels (1).
[940] [939] applied to [87].
[941] [940] applied to [168].
[942] [941] applied to [94].
[943] [108] applied to [942].
[944] the constant instDecidableNot.
[945] [427] applied to [94].
[946] [944] applied to [945].
[947] [468] applied to [168].
[948] [947] applied to [94].
[949] [946] applied to [948].
[950] [943] applied to [949].
[951] [122] applied to [942].
[952] [951] applied to [949].
[953] [110] applied to [952].
[954] [953] applied to [114].
[955] [121] applied to [954].
[956] [955] applied to [130].
[957] [950] applied to [956].
[958] [938] applied to [957].
[959] [935] applied to [958].
[960] [933] applied to [959].
[961] [272] applied to [926].
[962] [302] applied to [824].
[963] [962] applied to [742].
[964] [961] applied to [963].
[965] [964] applied to [931].
[966] [337] applied to [182].
[967] [966] applied to [824].
[968] [967] applied to [660].
[969] [968] applied to [742].
[970] [969] applied to [871].
[971] [970] applied to [803].
[972] [965] applied to [971].
[973] [314] applied to [931].
[974] [302] applied to [882].
[975] [974] applied to [809].
[976] [973] applied to [975].
[977] [498] applied to [723].
[978] [977] applied to [716].
[979] [978] applied to [192].
[980] [976] applied to [979].
[981] [972] applied to [980].
[982] [960] applied to [981].
[983] [924] applied to [982].
[984] [921] applied to [983].
[985] [910] applied to [984].
[986] [236] applied to [985].
[987] [240] applied to [234].
[988] [987] applied to [192].
[989] [138] applied to [246].
[990] [136] applied to [989].
[991] [136] applied to [990].
[992] [244] applied to [991].
[993] [992] applied to [192].
[994] [647] applied to [991].
[995] [994] applied to [192].
[996] [371] applied to [178].
[997] [659] applied to [996].
[998] [997] applied to [168].
[999] [302] applied to [998].
[1000] [659] applied to [176].
[1001] [1000] applied to [103].
[1002] [999] applied to [1001].
[1003] [652] applied to [1002].
[1004] [390] applied to [263].
[1005] [283] applied to [1004].
[1006] [390] applied to [327].
[1007] [1005] applied to [1006].
[1008] [273] applied to [1007].
[1009] [1008] applied to [192].
[1010] [1003] applied to [1009].
[1011] [1010] applied to [676].
[1012] [678] applied to [998].
[1013] [1012] applied to [1001].
[1014] [681] applied to [176].
[1015] [1014] applied to [998].
[1016] [684] applied to [176].
[1017] [1016] applied to [168].
[1018] [1017] applied to [703].
[1019] [1015] applied to [1018].
[1020] [1013] applied to [1019].
[1021] [1011] applied to [1020].
[1022] [272] applied to [1002].
[1023] [285] applied to [263].
[1024] [715] applied to [1023].
[1025] [1024] applied to [391].
[1026] [273] applied to [1025].
[1027] [1026] applied to [192].
[1028] [302] applied to [1027].
[1029] [722] applied to [327].
[1030] [715] applied to [1029].
[1031] [1030] applied to [725].
[1032] [273] applied to [1031].
[1033] [1032] applied to [192].
[1034] [1028] applied to [1033].
[1035] [1022] applied to [1034].
[1036] [1035] applied to [1009].
[1037] [337] applied to [998].
[1038] [1037] applied to [1027].
[1039] [1038] applied to [1001].
[1040] [1039] applied to [1033].
[1041] [272] applied to [998].
[1042] [285] applied to [737].
[1043] [392] applied to [1042].
[1044] [273] applied to [1043].
[1045] [1044] applied to [192].
[1046] [659] applied to [1045].
[1047] [1046] applied to [413].
[1048] [1041] applied to [1047].
[1049] [1048] applied to [1027].
[1050] [747] applied to [996].
[1051] [1050] applied to [1045].
[1052] [1051] applied to [168].
[1053] [1052] applied to [413].
[1054] [272] applied to [996].
[1055] the natural number literal 4.
[1056] [16] applied to [1055].
[1057] [19] applied to [1055].
[1058] [1056] applied to [1057].
[1059] [381] applied to [1058].
[1060] [273] applied to [1059].
[1061] [1060] applied to [192].
[1062] [414] applied to [1061].
[1063] [1054] applied to [1062].
[1064] [1063] applied to [1045].
[1065] [423] applied to [178].
[1066] [1065] applied to [1061].
[1067] [1066] applied to [432].
[1068] [314] applied to [1061].
[1069] [1068] applied to [178].
[1070] the constant Lean.Omega.LinearCombo.coordinate_eval_4.
[1071] [1070] applied to [154].
[1072] [1071] applied to [169].
[1073] [1072] applied to [171].
[1074] [1073] applied to [174].
[1075] [1074] applied to [178].
[1076] [1075] applied to [186].
[1077] [1069] applied to [1076].
[1078] [1067] applied to [1077].
[1079] [1064] applied to [1078].
[1080] [314] applied to [1045].
[1081] [273] applied to [1042].
[1082] [1081] applied to [192].
[1083] [414] applied to [1082].
[1084] [1080] applied to [1083].
[1085] [449] applied to [1042].
[1086] [1085] applied to [192].
[1087] [453] applied to [737].
[1088] [455] applied to [1087].
[1089] [108] applied to [1088].
[1090] [460] applied to [1087].
[1091] [1090] applied to [473].
[1092] [472] applied to [737].
[1093] [1091] applied to [1092].
[1094] [1089] applied to [1093].
[1095] [122] applied to [1088].
[1096] [1095] applied to [1093].
[1097] [110] applied to [1096].
[1098] [1097] applied to [114].
[1099] [121] applied to [1098].
[1100] [1099] applied to [130].
[1101] [1094] applied to [1100].
[1102] [1086] applied to [1101].
[1103] [1084] applied to [1102].
[1104] [1079] applied to [1103].
[1105] [1053] applied to [1104].
[1106] [1105] applied to [432].
[1107] [1049] applied to [1106].
[1108] [314] applied to [1027].
[1109] [273] applied to [1023].
[1110] [1109] applied to [192].
[1111] [659] applied to [1110].
[1112] [1111] applied to [413].
[1113] [1108] applied to [1112].
[1114] [813] applied to [1023].
[1115] [1114] applied to [391].
[1116] [1115] applied to [192].
[1117] [1113] applied to [1116].
[1118] [1107] applied to [1117].
[1119] [1040] applied to [1118].
[1120] [272] applied to [1001].
[1121] [715] applied to [328].
[1122] [1121] applied to [725].
[1123] [273] applied to [1122].
[1124] [1123] applied to [192].
[1125] [659] applied to [1124].
[1126] [1125] applied to [827].
[1127] [1120] applied to [1126].
[1128] [1127] applied to [1033].
[1129] [747] applied to [176].
[1130] [1129] applied to [1124].
[1131] [1130] applied to [103].
[1132] [1131] applied to [827].
[1133] [272] applied to [176].
[1134] [659] applied to [171].
[1135] [1134] applied to [837].
[1136] [1133] applied to [1135].
[1137] [1136] applied to [1124].
[1138] [841] applied to [64].
[1139] [1138] applied to [43].
[1140] [1137] applied to [1139].
[1141] [272] applied to [1135].
[1142] [659] applied to [528].
[1143] [1142] applied to [827].
[1144] [1141] applied to [1143].
[1145] [1144] applied to [1124].
[1146] [747] applied to [171].
[1147] [1146] applied to [528].
[1148] [1147] applied to [837].
[1149] [1148] applied to [827].
[1150] [1149] applied to [549].
[1151] [1150] applied to [859].
[1152] [1145] applied to [1151].
[1153] [314] applied to [1124].
[1154] [659] applied to [605].
[1155] [1154] applied to [827].
[1156] [1153] applied to [1155].
[1157] [813] applied to [328].
[1158] [1157] applied to [725].
[1159] [1158] applied to [192].
[1160] [1156] applied to [1159].
[1161] [1152] applied to [1160].
[1162] [1140] applied to [1161].
[1163] [1132] applied to [1162].
[1164] [1163] applied to [877].
[1165] [1128] applied to [1164].
[1166] [314] applied to [1033].
[1167] [273] applied to [1029].
[1168] [1167] applied to [192].
[1169] [659] applied to [1168].
[1170] [1169] applied to [827].
[1171] [1166] applied to [1170].
[1172] [813] applied to [1029].
[1173] [1172] applied to [725].
[1174] [1173] applied to [192].
[1175] [1171] applied to [1174].
[1176] [1165] applied to [1175].
[1177] [1119] applied to [1176].
[1178] [1036] applied to [1177].
[1179] [314] applied to [1009].
[1180] [273] applied to [1004].
[1181] [1180] applied to [192].
[1182] [302] applied to [1181].
[1183] [273] applied to [1006].
[1184] [1183] applied to [192].
[1185] [1182] applied to [1184].
[1186] [1179] applied to [1185].
[1187] [498] applied to [1004].
[1188] [1187] applied to [1006].
[1189] [1188] applied to [192].
[1190] [1186] applied to [1189].
[1191] [1178] applied to [1190].
[1192] [1021] applied to [1191].
[1193] [995] applied to [1192].
[1194] [993] applied to [1193].
[1195] [988] applied to [1194].
[1196] [922] applied to [234].
[1197] [1196] applied to [192].
[1198] [302] applied to [176].
[1199] [1198] applied to [996].
[1200] [652] applied to [1199].
[1201] [283] applied to [1029].
[1202] [1201] applied to [1023].
[1203] [273] applied to [1202].
[1204] [1203] applied to [192].
[1205] [1200] applied to [1204].
[1206] [1205] applied to [676].
[1207] [678] applied to [176].
[1208] [1207] applied to [996].
[1209] [936] applied to [176].
[1210] [1209] applied to [168].
[1211] [1210] applied to [957].
[1212] [1208] applied to [1211].
[1213] [1206] applied to [1212].
[1214] [272] applied to [1199].
[1215] [302] applied to [1124].
[1216] [1215] applied to [1045].
[1217] [1214] applied to [1216].
[1218] [1217] applied to [1204].
[1219] [337] applied to [176].
[1220] [1219] applied to [1124].
[1221] [1220] applied to [996].
[1222] [1221] applied to [1045].
[1223] [1222] applied to [1162].
[1224] [1223] applied to [1104].
[1225] [1218] applied to [1224].
[1226] [314] applied to [1204].
[1227] [302] applied to [1168].
[1228] [1227] applied to [1110].
[1229] [1226] applied to [1228].
[1230] [498] applied to [1029].
[1231] [1230] applied to [1023].
[1232] [1231] applied to [192].
[1233] [1229] applied to [1232].
[1234] [1225] applied to [1233].
[1235] [1213] applied to [1234].
[1236] [1197] applied to [1235].
[1237] [1195] applied to [1236].
[1238] [986] applied to [1237].
[1239] [219] applied to [1238].
[1240] [203] applied to [1239].
[1241] [85] applied to [206].
[1242] [1241] applied to [198].
[1243] [204] applied to [1242].
[1244] [211] applied to [245].
[1245] [209] applied to [1244].
[1246] [136] applied to [1245].
[1247] [211] applied to [1246].
[1248] [136] applied to [1247].
[1249] [1243] applied to [1248].
[1250] [1249] applied to [192].
[1251] [253] applied to [1242].
[1252] [1251] applied to [103].
[1253] [1252] applied to [258].
[1254] [1253] applied to [103].
[1255] [136] applied to [1244].
[1256] [137] applied to [1255].
[1257] [136] applied to [1256].
[1258] [138] applied to [1257].
[1259] [1254] applied to [1258].
[1260] [1259] applied to [192].
[1261] [1260] applied to [644].
[1262] [646] applied to [104].
[1263] [1262] applied to [1258].
[1264] [1263] applied to [192].
[1265] [152] applied to [68].
[1266] [302] applied to [1265].
[1267] [12] applied to [181].
[1268] [1267] applied to [21].
[1269] [152] applied to [1268].
[1270] [659] applied to [1269].
[1271] [1270] applied to [103].
[1272] [1266] applied to [1271].
[1273] [652] applied to [1272].
[1274] [722] applied to [234].
[1275] [283] applied to [1274].
[1276] [390] applied to [918].
[1277] [1275] applied to [1276].
[1278] [273] applied to [1277].
[1279] [1278] applied to [192].
[1280] [1273] applied to [1279].
[1281] [1280] applied to [676].
[1282] [678] applied to [1265].
[1283] [1282] applied to [1271].
[1284] [681] applied to [1269].
[1285] [1284] applied to [1265].
[1286] the constant Lean.Omega.Int.ofNat_lt_of_lt.
[1287] [1286] applied to [1268].
[1288] [1287] applied to [68].
[1289] [1288] applied to [24].
[1290] [1285] applied to [1289].
[1291] [1283] applied to [1290].
[1292] [1281] applied to [1291].
[1293] [272] applied to [1272].
[1294] [302] applied to [1204].
[1295] [722] applied to [918].
[1296] [715] applied to [1295].
[1297] [1296] applied to [725].
[1298] [273] applied to [1297].
[1299] [1298] applied to [192].
[1300] [1294] applied to [1299].
[1301] [1293] applied to [1300].
[1302] [1301] applied to [1279].
[1303] [337] applied to [1265].
[1304] [1303] applied to [1204].
[1305] [1304] applied to [1271].
[1306] [1305] applied to [1299].
[1307] [272] applied to [1265].
[1308] [349] applied to [176].
[1309] [1308] applied to [351].
[1310] [1307] applied to [1309].
[1311] [1310] applied to [1204].
[1312] [355] applied to [66].
[1313] [1312] applied to [21].
[1314] [1311] applied to [1313].
[1315] [1308] applied to [168].
[1316] [272] applied to [1315].
[1317] [1316] applied to [1199].
[1318] [1317] applied to [1204].
[1319] [376] applied to [176].
[1320] [1319] applied to [168].
[1321] [1318] applied to [1320].
[1322] [1321] applied to [1234].
[1323] [1314] applied to [1322].
[1324] [1306] applied to [1323].
[1325] [272] applied to [1271].
[1326] [659] applied to [931].
[1327] [1326] applied to [827].
[1328] [1325] applied to [1327].
[1329] [1328] applied to [1299].
[1330] [747] applied to [1269].
[1331] [1330] applied to [931].
[1332] [1331] applied to [103].
[1333] [1332] applied to [827].
[1334] [272] applied to [1269].
[1335] [349] applied to [182].
[1336] [1335] applied to [351].
[1337] [1334] applied to [1336].
[1338] [1337] applied to [931].
[1339] [355] applied to [181].
[1340] [1339] applied to [21].
[1341] [1338] applied to [1340].
[1342] [1335] applied to [168].
[1343] [272] applied to [1342].
[1344] [1343] applied to [926].
[1345] [1344] applied to [931].
[1346] [376] applied to [182].
[1347] [1346] applied to [168].
[1348] [1345] applied to [1347].
[1349] [1348] applied to [981].
[1350] [1341] applied to [1349].
[1351] [1333] applied to [1350].
[1352] [1351] applied to [877].
[1353] [1329] applied to [1352].
[1354] [314] applied to [1299].
[1355] [273] applied to [1295].
[1356] [1355] applied to [192].
[1357] [659] applied to [1356].
[1358] [1357] applied to [827].
[1359] [1354] applied to [1358].
[1360] [813] applied to [1295].
[1361] [1360] applied to [725].
[1362] [1361] applied to [192].
[1363] [1359] applied to [1362].
[1364] [1353] applied to [1363].
[1365] [1324] applied to [1364].
[1366] [1302] applied to [1365].
[1367] [314] applied to [1279].
[1368] [273] applied to [1274].
[1369] [1368] applied to [192].
[1370] [302] applied to [1369].
[1371] [273] applied to [1276].
[1372] [1371] applied to [192].
[1373] [1370] applied to [1372].
[1374] [1367] applied to [1373].
[1375] [498] applied to [1274].
[1376] [1375] applied to [1276].
[1377] [1376] applied to [192].
[1378] [1374] applied to [1377].
[1379] [1366] applied to [1378].
[1380] [1292] applied to [1379].
[1381] [1264] applied to [1380].
[1382] [1261] applied to [1381].
[1383] [1250] applied to [1382].
[1384] [1240] applied to [1383].
[1385] [193] applied to [1384].
[1386] the function of one explicit argument "h₁" of type [70], returning [1385].
[1387] [83] applied to [1386].
[1388] [1241] applied to [95].
[1389] [84] applied to [1388].
[1390] [111] applied to [1388].
[1391] [110] applied to [1390].
[1392] [1391] applied to [114].
[1393] [108] applied to [1392].
[1394] [117] applied to [1390].
[1395] [1394] applied to [114].
[1396] [1393] applied to [1395].
[1397] [122] applied to [1392].
[1398] [1397] applied to [1395].
[1399] [110] applied to [1398].
[1400] [1399] applied to [114].
[1401] [121] applied to [1400].
[1402] [1401] applied to [130].
[1403] [1396] applied to [1402].
[1404] [1389] applied to [1403].
[1405] [138] applied to [318].
[1406] [138] applied to [1405].
[1407] [136] applied to [1406].
[1408] [137] applied to [1407].
[1409] [136] applied to [1408].
[1410] [1404] applied to [1409].
[1411] [179] applied to [140].
[1412] [185] applied to [1411].
[1413] [175] applied to [1412].
[1414] [172] applied to [1413].
[1415] [170] applied to [1414].
[1416] [155] applied to [1415].
[1417] [148] applied to [1416].
[1418] [1410] applied to [1417].
[1419] [196] applied to [1242].
[1420] [1419] applied to [1409].
[1421] [1420] applied to [1417].
[1422] [211] applied to [1244].
[1423] [136] applied to [1422].
[1424] [209] applied to [1423].
[1425] [136] applied to [1424].
[1426] [208] applied to [1425].
[1427] [1426] applied to [1417].
[1428] [211] applied to [212].
[1429] [137] applied to [1428].
[1430] [209] applied to [1429].
[1431] [136] applied to [1430].
[1432] [224] applied to [1431].
[1433] [1432] applied to [104].
[1434] [137] applied to [915].
[1435] [136] applied to [1434].
[1436] [136] applied to [1435].
[1437] [1433] applied to [1436].
[1438] [1437] applied to [1417].
[1439] [240] applied to [1431].
[1440] [1439] applied to [1417].
[1441] [209] applied to [245].
[1442] [138] applied to [1441].
[1443] [211] applied to [1442].
[1444] [136] applied to [1443].
[1445] [244] applied to [1444].
[1446] [1445] applied to [1417].
[1447] [138] applied to [262].
[1448] [260] applied to [1447].
[1449] [1448] applied to [1417].
[1450] [269] applied to [1417].
[1451] [293] applied to [1417].
[1452] [272] applied to [1451].
[1453] [1452] applied to [310].
[1454] [1453] applied to [94].
[1455] [315] applied to [1451].
[1456] [323] applied to [1417].
[1457] [302] applied to [1456].
[1458] [332] applied to [1417].
[1459] [1457] applied to [1458].
[1460] [317] applied to [1459].
[1461] [1460] applied to [1451].
[1462] [338] applied to [1456].
[1463] [1462] applied to [309].
[1464] [1463] applied to [1458].
[1465] [353] applied to [1456].
[1466] [1465] applied to [357].
[1467] [374] applied to [1456].
[1468] [1467] applied to [378].
[1469] [386] applied to [1417].
[1470] [302] applied to [1469].
[1471] [395] applied to [1417].
[1472] [1470] applied to [1471].
[1473] [380] applied to [1472].
[1474] [1473] applied to [1456].
[1475] [400] applied to [1469].
[1476] [1475] applied to [372].
[1477] [1476] applied to [1471].
[1478] [314] applied to [1469].
[1479] [1478] applied to [154].
[1480] [407] applied to [1415].
[1481] [1479] applied to [1480].
[1482] [1477] applied to [1481].
[1483] [412] applied to [1417].
[1484] [370] applied to [1483].
[1485] [416] applied to [1417].
[1486] [1484] applied to [1485].
[1487] [411] applied to [1486].
[1488] [1487] applied to [1471].
[1489] [422] applied to [1483].
[1490] [1489] applied to [169].
[1491] [1490] applied to [1485].
[1492] [427] applied to [1483].
[1493] [121] applied to [1492].
[1494] [1493] applied to [431].
[1495] [1491] applied to [1494].
[1496] [314] applied to [1485].
[1497] [1496] applied to [169].
[1498] [438] applied to [1414].
[1499] [1497] applied to [1498].
[1500] [1495] applied to [1499].
[1501] [1488] applied to [1500].
[1502] [314] applied to [1471].
[1503] [444] applied to [1417].
[1504] [1484] applied to [1503].
[1505] [1502] applied to [1504].
[1506] [450] applied to [1417].
[1507] [1506] applied to [484].
[1508] [1505] applied to [1507].
[1509] [1501] applied to [1508].
[1510] [1482] applied to [1509].
[1511] [1474] applied to [1510].
[1512] [314] applied to [1456].
[1513] [491] applied to [1417].
[1514] [302] applied to [1513].
[1515] [494] applied to [1417].
[1516] [1514] applied to [1515].
[1517] [1512] applied to [1516].
[1518] [500] applied to [1417].
[1519] [1517] applied to [1518].
[1520] [1511] applied to [1519].
[1521] [1468] applied to [1520].
[1522] [1466] applied to [1521].
[1523] [1464] applied to [1522].
[1524] [510] applied to [1458].
[1525] [1524] applied to [513].
[1526] [520] applied to [1458].
[1527] [1526] applied to [523].
[1528] [527] applied to [1417].
[1529] [302] applied to [1528].
[1530] [533] applied to [1417].
[1531] [1529] applied to [1530].
[1532] [525] applied to [1531].
[1533] [1532] applied to [1458].
[1534] [538] applied to [1528].
[1535] [1534] applied to [518].
[1536] [1535] applied to [1530].
[1537] [314] applied to [1528].
[1538] [1537] applied to [171].
[1539] [547] applied to [1413].
[1540] [1538] applied to [1539].
[1541] [1536] applied to [1540].
[1542] [557] applied to [1417].
[1543] [1484] applied to [1542].
[1544] [551] applied to [1543].
[1545] [1544] applied to [1530].
[1546] [1489] applied to [174].
[1547] [1546] applied to [1542].
[1548] [1547] applied to [1494].
[1549] [314] applied to [1542].
[1550] [1549] applied to [174].
[1551] [571] applied to [1412].
[1552] [1550] applied to [1551].
[1553] [1548] applied to [1552].
[1554] [1545] applied to [1553].
[1555] [314] applied to [1530].
[1556] [577] applied to [1417].
[1557] [1484] applied to [1556].
[1558] [1555] applied to [1557].
[1559] [581] applied to [1417].
[1560] [1559] applied to [597].
[1561] [1558] applied to [1560].
[1562] [1554] applied to [1561].
[1563] [1541] applied to [1562].
[1564] [1533] applied to [1563].
[1565] [314] applied to [1458].
[1566] [604] applied to [1417].
[1567] [302] applied to [1566].
[1568] [607] applied to [1417].
[1569] [1567] applied to [1568].
[1570] [1565] applied to [1569].
[1571] [612] applied to [1417].
[1572] [1570] applied to [1571].
[1573] [1564] applied to [1572].
[1574] [1527] applied to [1573].
[1575] [1525] applied to [1574].
[1576] [1523] applied to [1575].
[1577] [1461] applied to [1576].
[1578] [314] applied to [1451].
[1579] [621] applied to [1417].
[1580] [302] applied to [1579].
[1581] [624] applied to [1417].
[1582] [1580] applied to [1581].
[1583] [1578] applied to [1582].
[1584] [629] applied to [1417].
[1585] [1583] applied to [1584].
[1586] [1577] applied to [1585].
[1587] [1455] applied to [1586].
[1588] [1454] applied to [1587].
[1589] [1588] applied to [642].
[1590] [1450] applied to [1589].
[1591] [1449] applied to [1590].
[1592] [647] applied to [1447].
[1593] [1592] applied to [1417].
[1594] [1005] applied to [671].
[1595] [273] applied to [1594].
[1596] [1595] applied to [1417].
[1597] [667] applied to [1596].
[1598] [1597] applied to [676].
[1599] [1598] applied to [706].
[1600] [1026] applied to [1417].
[1601] [302] applied to [1600].
[1602] [727] applied to [1417].
[1603] [1601] applied to [1602].
[1604] [708] applied to [1603].
[1605] [1604] applied to [1596].
[1606] [732] applied to [1600].
[1607] [1606] applied to [665].
[1608] [1607] applied to [1602].
[1609] [1044] applied to [1417].
[1610] [659] applied to [1609].
[1611] [1610] applied to [1483].
[1612] [736] applied to [1611].
[1613] [1612] applied to [1600].
[1614] [748] applied to [1609].
[1615] [1614] applied to [168].
[1616] [1615] applied to [1483].
[1617] [1060] applied to [1417].
[1618] [1484] applied to [1617].
[1619] [752] applied to [1618].
[1620] [1619] applied to [1609].
[1621] [1489] applied to [184].
[1622] [1621] applied to [1617].
[1623] [1622] applied to [1494].
[1624] [314] applied to [1617].
[1625] [1624] applied to [184].
[1626] [1074] applied to [184].
[1627] [1626] applied to [1411].
[1628] [1625] applied to [1627].
[1629] [1623] applied to [1628].
[1630] [1620] applied to [1629].
[1631] [314] applied to [1609].
[1632] [1081] applied to [1417].
[1633] [1484] applied to [1632].
[1634] [1631] applied to [1633].
[1635] [1085] applied to [1417].
[1636] [1635] applied to [1101].
[1637] [1634] applied to [1636].
[1638] [1630] applied to [1637].
[1639] [1616] applied to [1638].
[1640] [1639] applied to [1494].
[1641] [1613] applied to [1640].
[1642] [314] applied to [1600].
[1643] [1109] applied to [1417].
[1644] [659] applied to [1643].
[1645] [1644] applied to [1483].
[1646] [1642] applied to [1645].
[1647] [1115] applied to [1417].
[1648] [1646] applied to [1647].
[1649] [1641] applied to [1648].
[1650] [1608] applied to [1649].
[1651] [823] applied to [1417].
[1652] [659] applied to [1651].
[1653] [826] applied to [1417].
[1654] [1652] applied to [1653].
[1655] [820] applied to [1654].
[1656] [1655] applied to [1602].
[1657] [831] applied to [1651].
[1658] [1657] applied to [103].
[1659] [1658] applied to [1653].
[1660] [839] applied to [1651].
[1661] [1660] applied to [843].
[1662] [659] applied to [1469].
[1663] [1662] applied to [1653].
[1664] [845] applied to [1663].
[1665] [1664] applied to [1651].
[1666] [850] applied to [1469].
[1667] [1666] applied to [837].
[1668] [1667] applied to [1653].
[1669] [1668] applied to [1481].
[1670] [855] applied to [1653].
[1671] [121] applied to [1670].
[1672] [1671] applied to [858].
[1673] [1669] applied to [1672].
[1674] [1665] applied to [1673].
[1675] [314] applied to [1651].
[1676] [659] applied to [1513].
[1677] [1676] applied to [1653].
[1678] [1675] applied to [1677].
[1679] [867] applied to [1417].
[1680] [1678] applied to [1679].
[1681] [1674] applied to [1680].
[1682] [1661] applied to [1681].
[1683] [1659] applied to [1682].
[1684] [873] applied to [1653].
[1685] [121] applied to [1684].
[1686] [1685] applied to [876].
[1687] [1683] applied to [1686].
[1688] [1656] applied to [1687].
[1689] [314] applied to [1602].
[1690] [881] applied to [1417].
[1691] [659] applied to [1690].
[1692] [1691] applied to [1653].
[1693] [1689] applied to [1692].
[1694] [887] applied to [1417].
[1695] [1693] applied to [1694].
[1696] [1688] applied to [1695].
[1697] [1650] applied to [1696].
[1698] [1605] applied to [1697].
[1699] [314] applied to [1596].
[1700] [1180] applied to [1417].
[1701] [302] applied to [1700].
[1702] [897] applied to [1417].
[1703] [1701] applied to [1702].
[1704] [1699] applied to [1703].
[1705] [1187] applied to [671].
[1706] [1705] applied to [1417].
[1707] [1704] applied to [1706].
[1708] [1698] applied to [1707].
[1709] [1599] applied to [1708].
[1710] [1593] applied to [1709].
[1711] [1591] applied to [1710].
[1712] [1446] applied to [1711].
[1713] [1440] applied to [1712].
[1714] [137] applied to [916].
[1715] [914] applied to [1714].
[1716] [1715] applied to [1417].
[1717] [1716] applied to [1590].
[1718] [922] applied to [1714].
[1719] [1718] applied to [1417].
[1720] [928] applied to [1023].
[1721] [273] applied to [1720].
[1722] [1721] applied to [1417].
[1723] [927] applied to [1722].
[1724] [1723] applied to [676].
[1725] [1724] applied to [959].
[1726] [302] applied to [1651].
[1727] [1726] applied to [1609].
[1728] [961] applied to [1727].
[1729] [1728] applied to [1722].
[1730] [966] applied to [1651].
[1731] [1730] applied to [660].
[1732] [1731] applied to [1609].
[1733] [1732] applied to [1682].
[1734] [1733] applied to [1638].
[1735] [1729] applied to [1734].
[1736] [314] applied to [1722].
[1737] [302] applied to [1690].
[1738] [1737] applied to [1643].
[1739] [1736] applied to [1738].
[1740] [977] applied to [1023].
[1741] [1740] applied to [1417].
[1742] [1739] applied to [1741].
[1743] [1735] applied to [1742].
[1744] [1725] applied to [1743].
[1745] [1719] applied to [1744].
[1746] [1717] applied to [1745].
[1747] [1713] applied to [1746].
[1748] [1438] applied to [1747].
[1749] [240] applied to [1436].
[1750] [1749] applied to [1417].
[1751] [138] applied to [261].
[1752] [136] applied to [1751].
[1753] [136] applied to [1752].
[1754] [244] applied to [1753].
[1755] [1754] applied to [1417].
[1756] [647] applied to [1753].
[1757] [1756] applied to [1417].
[1758] [670] applied to [1006].
[1759] [273] applied to [1758].
[1760] [1759] applied to [1417].
[1761] [1003] applied to [1760].
[1762] [1761] applied to [676].
[1763] [1762] applied to [1020].
[1764] [719] applied to [1417].
[1765] [302] applied to [1764].
[1766] [1032] applied to [1417].
[1767] [1765] applied to [1766].
[1768] [1022] applied to [1767].
[1769] [1768] applied to [1760].
[1770] [1037] applied to [1764].
[1771] [1770] applied to [1001].
[1772] [1771] applied to [1766].
[1773] [741] applied to [1417].
[1774] [659] applied to [1773].
[1775] [1774] applied to [1483].
[1776] [1041] applied to [1775].
[1777] [1776] applied to [1764].
[1778] [1050] applied to [1773].
[1779] [1778] applied to [168].
[1780] [1779] applied to [1483].
[1781] [758] applied to [1417].
[1782] [1484] applied to [1781].
[1783] [1054] applied to [1782].
[1784] [1783] applied to [1773].
[1785] [1489] applied to [178].
[1786] [1785] applied to [1781].
[1787] [1786] applied to [1494].
[1788] [314] applied to [1781].
[1789] [1788] applied to [178].
[1790] [772] applied to [184].
[1791] [1790] applied to [178].
[1792] [1791] applied to [140].
[1793] [1789] applied to [1792].
[1794] [1787] applied to [1793].
[1795] [1784] applied to [1794].
[1796] [314] applied to [1773].
[1797] [780] applied to [1417].
[1798] [1484] applied to [1797].
[1799] [1796] applied to [1798].
[1800] [784] applied to [1417].
[1801] [1800] applied to [800].
[1802] [1799] applied to [1801].
[1803] [1795] applied to [1802].
[1804] [1780] applied to [1803].
[1805] [1804] applied to [1494].
[1806] [1777] applied to [1805].
[1807] [314] applied to [1764].
[1808] [808] applied to [1417].
[1809] [659] applied to [1808].
[1810] [1809] applied to [1483].
[1811] [1807] applied to [1810].
[1812] [815] applied to [1417].
[1813] [1811] applied to [1812].
[1814] [1806] applied to [1813].
[1815] [1772] applied to [1814].
[1816] [1123] applied to [1417].
[1817] [659] applied to [1816].
[1818] [1817] applied to [1653].
[1819] [1120] applied to [1818].
[1820] [1819] applied to [1766].
[1821] [1129] applied to [1816].
[1822] [1821] applied to [103].
[1823] [1822] applied to [1653].
[1824] [1136] applied to [1816].
[1825] [1824] applied to [1139].
[1826] [659] applied to [1528].
[1827] [1826] applied to [1653].
[1828] [1141] applied to [1827].
[1829] [1828] applied to [1816].
[1830] [1146] applied to [1528].
[1831] [1830] applied to [837].
[1832] [1831] applied to [1653].
[1833] [1832] applied to [1540].
[1834] [1833] applied to [1672].
[1835] [1829] applied to [1834].
[1836] [314] applied to [1816].
[1837] [659] applied to [1566].
[1838] [1837] applied to [1653].
[1839] [1836] applied to [1838].
[1840] [1158] applied to [1417].
[1841] [1839] applied to [1840].
[1842] [1835] applied to [1841].
[1843] [1825] applied to [1842].
[1844] [1823] applied to [1843].
[1845] [1844] applied to [1686].
[1846] [1820] applied to [1845].
[1847] [314] applied to [1766].
[1848] [1167] applied to [1417].
[1849] [659] applied to [1848].
[1850] [1849] applied to [1653].
[1851] [1847] applied to [1850].
[1852] [1173] applied to [1417].
[1853] [1851] applied to [1852].
[1854] [1846] applied to [1853].
[1855] [1815] applied to [1854].
[1856] [1769] applied to [1855].
[1857] [314] applied to [1760].
[1858] [894] applied to [1417].
[1859] [302] applied to [1858].
[1860] [1183] applied to [1417].
[1861] [1859] applied to [1860].
[1862] [1857] applied to [1861].
[1863] [901] applied to [1006].
[1864] [1863] applied to [1417].
[1865] [1862] applied to [1864].
[1866] [1856] applied to [1865].
[1867] [1763] applied to [1866].
[1868] [1757] applied to [1867].
[1869] [1755] applied to [1868].
[1870] [1750] applied to [1869].
[1871] [922] applied to [1436].
[1872] [1871] applied to [1417].
[1873] [1201] applied to [716].
[1874] [273] applied to [1873].
[1875] [1874] applied to [1417].
[1876] [1200] applied to [1875].
[1877] [1876] applied to [676].
[1878] [1877] applied to [1212].
[1879] [302] applied to [1816].
[1880] [1879] applied to [1773].
[1881] [1214] applied to [1880].
[1882] [1881] applied to [1875].
[1883] [1219] applied to [1816].
[1884] [1883] applied to [996].
[1885] [1884] applied to [1773].
[1886] [1885] applied to [1843].
[1887] [1886] applied to [1803].
[1888] [1882] applied to [1887].
[1889] [314] applied to [1875].
[1890] [302] applied to [1848].
[1891] [1890] applied to [1808].
[1892] [1889] applied to [1891].
[1893] [1230] applied to [716].
[1894] [1893] applied to [1417].
[1895] [1892] applied to [1894].
[1896] [1888] applied to [1895].
[1897] [1878] applied to [1896].
[1898] [1872] applied to [1897].
[1899] [1870] applied to [1898].
[1900] [1748] applied to [1899].
[1901] [1427] applied to [1900].
[1902] [1421] applied to [1901].
[1903] [1243] applied to [1425].
[1904] [1903] applied to [1417].
[1905] [1251] applied to [104].
[1906] [1905] applied to [258].
[1907] [1906] applied to [103].
[1908] [138] applied to [1255].
[1909] [136] applied to [1908].
[1910] [137] applied to [1909].
[1911] [1907] applied to [1910].
[1912] [1911] applied to [1417].
[1913] [1912] applied to [1590].
[1914] [1262] applied to [1910].
[1915] [1914] applied to [1417].
[1916] [302] applied to [1269].
[1917] [659] applied to [1265].
[1918] [1917] applied to [103].
[1919] [1916] applied to [1918].
[1920] [652] applied to [1919].
[1921] [722] applied to [1714].
[1922] [283] applied to [1921].
[1923] [390] applied to [1436].
[1924] [1922] applied to [1923].
[1925] [273] applied to [1924].
[1926] [1925] applied to [1417].
[1927] [1920] applied to [1926].
[1928] [1927] applied to [676].
[1929] [678] applied to [1269].
[1930] [1929] applied to [1918].
[1931] [681] applied to [1265].
[1932] [1931] applied to [1269].
[1933] [1286] applied to [68].
[1934] [1933] applied to [1268].
[1935] [1934] applied to [24].
[1936] [1932] applied to [1935].
[1937] [1930] applied to [1936].
[1938] [1928] applied to [1937].
[1939] [272] applied to [1919].
[1940] [302] applied to [1722].
[1941] [722] applied to [1436].
[1942] [715] applied to [1941].
[1943] [1942] applied to [725].
[1944] [273] applied to [1943].
[1945] [1944] applied to [1417].
[1946] [1940] applied to [1945].
[1947] [1939] applied to [1946].
[1948] [1947] applied to [1926].
[1949] [337] applied to [1269].
[1950] [1949] applied to [1722].
[1951] [1950] applied to [1918].
[1952] [1951] applied to [1945].
[1953] [1337] applied to [1722].
[1954] [1953] applied to [1340].
[1955] [1344] applied to [1722].
[1956] [1955] applied to [1347].
[1957] [1956] applied to [1743].
[1958] [1954] applied to [1957].
[1959] [1952] applied to [1958].
[1960] [272] applied to [1918].
[1961] [659] applied to [1875].
[1962] [1961] applied to [1653].
[1963] [1960] applied to [1962].
[1964] [1963] applied to [1945].
[1965] [747] applied to [1265].
[1966] [1965] applied to [1875].
[1967] [1966] applied to [103].
[1968] [1967] applied to [1653].
[1969] [1310] applied to [1875].
[1970] [1969] applied to [1313].
[1971] [1317] applied to [1875].
[1972] [1971] applied to [1320].
[1973] [1972] applied to [1896].
[1974] [1970] applied to [1973].
[1975] [1968] applied to [1974].
[1976] [1975] applied to [1686].
[1977] [1964] applied to [1976].
[1978] [314] applied to [1945].
[1979] [273] applied to [1941].
[1980] [1979] applied to [1417].
[1981] [659] applied to [1980].
[1982] [1981] applied to [1653].
[1983] [1978] applied to [1982].
[1984] [813] applied to [1941].
[1985] [1984] applied to [725].
[1986] [1985] applied to [1417].
[1987] [1983] applied to [1986].
[1988] [1977] applied to [1987].
[1989] [1959] applied to [1988].
[1990] [1948] applied to [1989].
[1991] [314] applied to [1926].
[1992] [273] applied to [1921].
[1993] [1992] applied to [1417].
[1994] [302] applied to [1993].
[1995] [273] applied to [1923].
[1996] [1995] applied to [1417].
[1997] [1994] applied to [1996].
[1998] [1991] applied to [1997].
[1999] [498] applied to [1921].
[2000] [1999] applied to [1923].
[2001] [2000] applied to [1417].
[2002] [1998] applied to [2001].
[2003] [1990] applied to [2002].
[2004] [1938] applied to [2003].
[2005] [1915] applied to [2004].
[2006] [1913] applied to [2005].
[2007] [1904] applied to [2006].
[2008] [1902] applied to [2007].
[2009] [1418] applied to [2008].
[2010] the function of one explicit argument "h₂" of type [76], returning [2009].
[2011] [1387] applied to [2010].
[2012] the function of one explicit argument "a._@._internal.0.Features.1073836311._hygCtx._hyg.65" of type [53], returning [2011].
[2013] the function of one explicit argument "h" of type [27], returning [2012].
[2014] the function of one explicit argument "b" of type [1], returning [2013].
[2015] the function of one explicit argument "a" of type [1], returning [2014].
The value (proof or definition) of Z2.flip._proof_1 is [2015].
```

## Declaration `half.match_1`

Axioms used: none.

Universe parameters: u_1.

```text
[1] the constant Nat.
[2] the universe Sort u_1.
[3] for every explicit argument "x._@.Init.Prelude.427477602._hygCtx.10.Init.Prelude.427477602._hygCtx._hyg.21" of type [1], the type [2].
[4] the constant Unit.
[5] the variable bound 2 binders out (0 = nearest).
[6] the constant OfNat.ofNat at universe levels (0).
[7] [6] applied to [1].
[8] the natural number literal 0.
[9] [7] applied to [8].
[10] the constant instOfNatNat.
[11] [10] applied to [8].
[12] [9] applied to [11].
[13] [5] applied to [12].
[14] for every explicit argument "_" of type [4], the type [13].
[15] the variable bound 3 binders out (0 = nearest).
[16] the natural number literal 1.
[17] [7] applied to [16].
[18] [10] applied to [16].
[19] [17] applied to [18].
[20] [15] applied to [19].
[21] for every explicit argument "_" of type [4], the type [20].
[22] the variable bound 4 binders out (0 = nearest).
[23] the constant Nat.succ.
[24] the variable bound 0 binders out (0 = nearest).
[25] [23] applied to [24].
[26] [23] applied to [25].
[27] [22] applied to [26].
[28] for every explicit argument "n" of type [1], the type [27].
[29] [22] applied to [15].
[30] for every explicit argument "h_3" of type [28], the type [29].
[31] for every explicit argument "h_2" of type [21], the type [30].
[32] for every explicit argument "h_1" of type [14], the type [31].
[33] for every explicit argument "x._@.Features.1294952987._hygCtx.5.Features.1294952987._hygCtx._hyg.16" of type [1], the type [32].
[34] for every explicit argument "motive" of type [3], the type [33].
The type (statement) of half.match_1 is [34].
[35] the constant Nat.casesOn at universe levels (u_1).
[36] the variable bound 5 binders out (0 = nearest).
[37] [36] applied to [24].
[38] the function of one explicit argument "x" of type [1], returning [37].
[39] [35] applied to [38].
[40] [39] applied to [15].
[41] the constant Unit.unit.
[42] [5] applied to [41].
[43] [40] applied to [42].
[44] the variable bound 6 binders out (0 = nearest).
[45] [44] applied to [25].
[46] the function of one explicit argument "x" of type [1], returning [45].
[47] [35] applied to [46].
[48] [47] applied to [24].
[49] [48] applied to [42].
[50] [5] applied to [24].
[51] the function of one explicit argument "a._@._internal._hyg.0" of type [1], returning [50].
[52] [49] applied to [51].
[53] the function of one explicit argument "n._@.Features.1294952987._hygCtx._hyg.39" of type [1], returning [52].
[54] [43] applied to [53].
[55] the function of one explicit argument "h_3" of type [28], returning [54].
[56] the function of one explicit argument "h_2" of type [21], returning [55].
[57] the function of one explicit argument "h_1" of type [14], returning [56].
[58] the function of one explicit argument "x._@.Features.1294952987._hygCtx.5.Features.1294952987._hygCtx._hyg.16" of type [1], returning [57].
[59] the function of one explicit argument "motive" of type [3], returning [58].
The value (proof or definition) of half.match_1 is [59].
```

## Declaration `Vec.sum.match_1`

Axioms used: none.

Universe parameters: u_1.

```text
[1] the constant Nat.
[2] the constant Vec.
[3] [2] applied to [1].
[4] the variable bound 0 binders out (0 = nearest).
[5] [3] applied to [4].
[6] the universe Sort u_1.
[7] for every explicit argument "x._@.Features.2803572646._hygCtx.10.Features.2803572646._hygCtx._hyg.31" of type [5], the type [6].
[8] for every explicit argument "x._@.Features.2803572646._hygCtx.9.Features.2803572646._hygCtx._hyg.28" of type [1], the type [7].
[9] the constant Unit.
[10] the variable bound 3 binders out (0 = nearest).
[11] the constant OfNat.ofNat at universe levels (0).
[12] [11] applied to [1].
[13] the natural number literal 0.
[14] [12] applied to [13].
[15] the constant instOfNatNat.
[16] [15] applied to [13].
[17] [14] applied to [16].
[18] [10] applied to [17].
[19] the constant Vec.nil.
[20] [19] applied to [1].
[21] [18] applied to [20].
[22] for every explicit argument "_" of type [9], the type [21].
[23] the variable bound 6 binders out (0 = nearest).
[24] the constant HAdd.hAdd at universe levels (0, 0, 0).
[25] [24] applied to [1].
[26] [25] applied to [1].
[27] [26] applied to [1].
[28] the constant instHAdd at universe levels (0).
[29] [28] applied to [1].
[30] the constant instAddNat.
[31] [29] applied to [30].
[32] [27] applied to [31].
[33] the variable bound 1 binders out (0 = nearest).
[34] [32] applied to [33].
[35] the natural number literal 1.
[36] [12] applied to [35].
[37] [15] applied to [35].
[38] [36] applied to [37].
[39] [34] applied to [38].
[40] [23] applied to [39].
[41] the constant Vec.cons.
[42] [41] applied to [1].
[43] the variable bound 2 binders out (0 = nearest).
[44] [42] applied to [43].
[45] [44] applied to [33].
[46] [45] applied to [4].
[47] [40] applied to [46].
[48] for every explicit argument "v" of type [5], the type [47].
[49] for every explicit argument "n._@.Features.2803572646._hygCtx._hyg.49" of type [1], the type [48].
[50] for every explicit argument "a" of type [1], the type [49].
[51] the variable bound 4 binders out (0 = nearest).
[52] [51] applied to [10].
[53] [52] applied to [43].
[54] for every explicit argument "h_2" of type [50], the type [53].
[55] for every explicit argument "h_1" of type [22], the type [54].
[56] for every explicit argument "x._@.Features.2803572646._hygCtx.10.Features.2803572646._hygCtx._hyg.31" of type [5], the type [55].
[57] for every explicit argument "x._@.Features.2803572646._hygCtx.9.Features.2803572646._hygCtx._hyg.28" of type [1], the type [56].
[58] for every explicit argument "motive" of type [8], the type [57].
The type (statement) of Vec.sum.match_1 is [58].
[59] the constant Vec.casesOn at universe levels (u_1).
[60] [59] applied to [1].
[61] the constant Eq at universe levels (1).
[62] [61] applied to [1].
[63] the variable bound 5 binders out (0 = nearest).
[64] [62] applied to [63].
[65] [64] applied to [33].
[66] the constant HEq at universe levels (1).
[67] [3] applied to [23].
[68] [66] applied to [67].
[69] [68] applied to [63].
[70] [3] applied to [43].
[71] [69] applied to [70].
[72] [71] applied to [33].
[73] the variable bound 8 binders out (0 = nearest).
[74] the variable bound 7 binders out (0 = nearest).
[75] [73] applied to [74].
[76] [75] applied to [23].
[77] for every explicit argument "h" of type [72], the type [76].
[78] for every explicit argument "h" of type [65], the type [77].
[79] the function of one explicit argument "x" of type [5], returning [78].
[80] the function of one explicit argument "a._@._internal._hyg.0" of type [1], returning [79].
[81] [60] applied to [80].
[82] [81] applied to [10].
[83] [82] applied to [43].
[84] [62] applied to [10].
[85] [84] applied to [17].
[86] the constant Eq.ndrec at universe levels (u_1, 1).
[87] [86] applied to [1].
[88] [87] applied to [17].
[89] [3] applied to [33].
[90] [66] applied to [89].
[91] [90] applied to [4].
[92] [3] applied to [17].
[93] [91] applied to [92].
[94] [93] applied to [20].
[95] [73] applied to [43].
[96] [95] applied to [33].
[97] for every explicit argument "h" of type [94], the type [96].
[98] for every explicit argument "x._@.Features.2803572646._hygCtx.10.Features.2803572646._hygCtx._hyg.31" of type [5], the type [97].
[99] the function of one explicit argument "x._@.Features.2803572646._hygCtx.9.Features.2803572646._hygCtx._hyg.28" of type [1], returning [98].
[100] [88] applied to [99].
[101] [66] applied to [92].
[102] [101] applied to [4].
[103] [102] applied to [92].
[104] [103] applied to [20].
[105] [86] applied to [92].
[106] [105] applied to [20].
[107] [73] applied to [17].
[108] [107] applied to [4].
[109] the function of one explicit argument "x._@.Features.2803572646._hygCtx.10.Features.2803572646._hygCtx._hyg.31" of type [92], returning [108].
[110] [106] applied to [109].
[111] the constant Unit.unit.
[112] [51] applied to [111].
[113] [110] applied to [112].
[114] [113] applied to [33].
[115] the constant Eq.symm at universe levels (1).
[116] [115] applied to [92].
[117] [116] applied to [33].
[118] [117] applied to [20].
[119] the constant eq_of_heq at universe levels (1).
[120] [119] applied to [92].
[121] [120] applied to [33].
[122] [121] applied to [20].
[123] [122] applied to [4].
[124] [118] applied to [123].
[125] [114] applied to [124].
[126] the function of one explicit argument "h._@.Features.2803572646._hygCtx._hyg.61" of type [104], returning [125].
[127] the function of one explicit argument "x._@.Features.2803572646._hygCtx.10.Features.2803572646._hygCtx._hyg.31" of type [92], returning [126].
[128] [100] applied to [127].
[129] [128] applied to [51].
[130] [115] applied to [1].
[131] [130] applied to [51].
[132] [131] applied to [17].
[133] [132] applied to [4].
[134] [129] applied to [133].
[135] [134] applied to [10].
[136] the function of one explicit argument "h._@.Features.2803572646._hygCtx._hyg.60" of type [85], returning [135].
[137] [83] applied to [136].
[138] [62] applied to [23].
[139] [138] applied to [39].
[140] [32] applied to [43].
[141] [140] applied to [38].
[142] [87] applied to [141].
[143] [32] applied to [51].
[144] [143] applied to [38].
[145] [3] applied to [144].
[146] [91] applied to [145].
[147] [42] applied to [63].
[148] [147] applied to [51].
[149] [148] applied to [10].
[150] [146] applied to [149].
[151] the variable bound 11 binders out (0 = nearest).
[152] [151] applied to [43].
[153] [152] applied to [33].
[154] for every explicit argument "h" of type [150], the type [153].
[155] for every explicit argument "x._@.Features.2803572646._hygCtx.10.Features.2803572646._hygCtx._hyg.31" of type [5], the type [154].
[156] the function of one explicit argument "x._@.Features.2803572646._hygCtx.9.Features.2803572646._hygCtx._hyg.28" of type [1], returning [155].
[157] [142] applied to [156].
[158] [3] applied to [141].
[159] [32] applied to [10].
[160] [159] applied to [38].
[161] [3] applied to [160].
[162] [66] applied to [161].
[163] [162] applied to [4].
[164] [163] applied to [161].
[165] [42] applied to [51].
[166] [165] applied to [10].
[167] [166] applied to [43].
[168] [164] applied to [167].
[169] [86] applied to [145].
[170] [169] applied to [149].
[171] [32] applied to [63].
[172] [171] applied to [38].
[173] [151] applied to [172].
[174] [173] applied to [4].
[175] the function of one explicit argument "x._@.Features.2803572646._hygCtx.10.Features.2803572646._hygCtx._hyg.31" of type [145], returning [174].
[176] [170] applied to [175].
[177] [23] applied to [63].
[178] [177] applied to [51].
[179] [178] applied to [10].
[180] [176] applied to [179].
[181] [180] applied to [33].
[182] [115] applied to [145].
[183] [182] applied to [33].
[184] [183] applied to [149].
[185] [119] applied to [145].
[186] [185] applied to [33].
[187] [186] applied to [149].
[188] [187] applied to [4].
[189] [184] applied to [188].
[190] [181] applied to [189].
[191] the function of one explicit argument "h._@.Features.2803572646._hygCtx._hyg.64" of type [168], returning [190].
[192] the function of one explicit argument "x._@.Features.2803572646._hygCtx.10.Features.2803572646._hygCtx._hyg.31" of type [158], returning [191].
[193] [157] applied to [192].
[194] [193] applied to [74].
[195] [130] applied to [74].
[196] [195] applied to [141].
[197] [196] applied to [4].
[198] [194] applied to [197].
[199] [198] applied to [23].
[200] the function of one explicit argument "h._@.Features.2803572646._hygCtx._hyg.63" of type [139], returning [199].
[201] the function of one explicit argument "a._@._internal.0.Features.2803572646._hygCtx._hyg.59" of type [5], returning [200].
[202] the function of one implicit argument "n._@.Features.2803572646._hygCtx._hyg.58" of type [1], returning [201].
[203] the function of one explicit argument "a._@._internal.0.Features.2803572646._hygCtx._hyg.57" of type [1], returning [202].
[204] [137] applied to [203].
[205] the constant Eq.refl at universe levels (1).
[206] [205] applied to [1].
[207] [206] applied to [10].
[208] [204] applied to [207].
[209] the constant HEq.refl at universe levels (1).
[210] [3] applied to [10].
[211] [209] applied to [210].
[212] [211] applied to [43].
[213] [208] applied to [212].
[214] the function of one explicit argument "h_2" of type [50], returning [213].
[215] the function of one explicit argument "h_1" of type [22], returning [214].
[216] the function of one explicit argument "x._@.Features.2803572646._hygCtx.10.Features.2803572646._hygCtx._hyg.31" of type [5], returning [215].
[217] the function of one explicit argument "x._@.Features.2803572646._hygCtx.9.Features.2803572646._hygCtx._hyg.28" of type [1], returning [216].
[218] the function of one explicit argument "motive" of type [8], returning [217].
The value (proof or definition) of Vec.sum.match_1 is [218].
```

## Declaration `ack._unary._proof_5`

Axioms used: Quot.sound, propext.

```text
[1] the constant Nat.
[2] the constant PSigma at universe levels (1, 1).
[3] [2] applied to [1].
[4] the function of one explicit argument "x._@.Init.Prelude.427477602._hygCtx._hyg.10" of type [1], returning [1].
[5] [3] applied to [4].
[6] the constant invImage at universe levels (1, 1).
[7] [6] applied to [5].
[8] the constant Prod at universe levels (0, 0).
[9] [8] applied to [1].
[10] [9] applied to [1].
[11] [7] applied to [10].
[12] the constant PSigma.casesOn at universe levels (1, 1, 1).
[13] [12] applied to [1].
[14] [13] applied to [4].
[15] the function of one explicit argument "_x" of type [5], returning [10].
[16] [14] applied to [15].
[17] the variable bound 0 binders out (0 = nearest).
[18] [16] applied to [17].
[19] the constant Prod.mk at universe levels (0, 0).
[20] [19] applied to [1].
[21] [20] applied to [1].
[22] the variable bound 1 binders out (0 = nearest).
[23] [21] applied to [22].
[24] [23] applied to [17].
[25] the function of one explicit argument "a._@._internal._hyg.0" of type [1], returning [24].
[26] the function of one explicit argument "a._@._internal._hyg.0" of type [1], returning [25].
[27] [18] applied to [26].
[28] the function of one explicit argument "x._@.Features.3103486730._hygCtx._hyg.93" of type [5], returning [27].
[29] [11] applied to [28].
[30] the constant Prod.instWellFoundedRelation at universe levels (0, 0).
[31] [30] applied to [1].
[32] [31] applied to [1].
[33] the constant sizeOfWFRel at universe levels (1).
[34] [33] applied to [1].
[35] the constant instSizeOfNat.
[36] [34] applied to [35].
[37] [32] applied to [36].
[38] [37] applied to [36].
[39] [29] applied to [38].
[40] field number 0 (counting from 0) of the WellFoundedRelation structure [39].
[41] [40] applied to [17].
[42] the constant PSigma.mk at universe levels (1, 1).
[43] [42] applied to [1].
[44] [43] applied to [4].
[45] the constant Nat.succ.
[46] the variable bound 2 binders out (0 = nearest).
[47] [45] applied to [46].
[48] [44] applied to [47].
[49] [45] applied to [22].
[50] [48] applied to [49].
[51] [41] applied to [50].
[52] for every explicit argument "a._@._internal._hyg.0" of type [51], the type [1].
[53] for every explicit argument "y" of type [5], the type [52].
[54] [44] applied to [46].
[55] the constant HAdd.hAdd at universe levels (0, 0, 0).
[56] [55] applied to [1].
[57] [56] applied to [1].
[58] [57] applied to [1].
[59] the constant instHAdd at universe levels (0).
[60] [59] applied to [1].
[61] the constant instAddNat.
[62] [60] applied to [61].
[63] [58] applied to [62].
[64] [63] applied to [46].
[65] the constant OfNat.ofNat at universe levels (0).
[66] [65] applied to [1].
[67] the natural number literal 1.
[68] [66] applied to [67].
[69] the constant instOfNatNat.
[70] [69] applied to [67].
[71] [68] applied to [70].
[72] [64] applied to [71].
[73] [44] applied to [72].
[74] [73] applied to [22].
[75] [17] applied to [74].
[76] the constant ack._unary._proof_4.
[77] [76] applied to [46].
[78] [77] applied to [22].
[79] [75] applied to [78].
[80] [54] applied to [79].
[81] [40] applied to [80].
[82] [81] applied to [50].
[83] for every explicit argument "x._@.Features.3103486730._hygCtx._hyg.95" of type [53], the type [82].
[84] for every explicit argument "n" of type [1], the type [83].
[85] for every explicit argument "m" of type [1], the type [84].
The type (statement) of ack._unary._proof_5 is [85].
[86] the constant id at universe levels (0).
[87] [40] applied to [74].
[88] [87] applied to [50].
[89] [86] applied to [88].
[90] the constant Prod.Lex at universe levels (0, 0).
[91] [90] applied to [1].
[92] [91] applied to [1].
[93] the constant LT.lt at universe levels (0).
[94] [93] applied to [1].
[95] the constant instLTNat.
[96] [94] applied to [95].
[97] [96] applied to [22].
[98] [97] applied to [17].
[99] the function of one explicit argument "x2._@.Init.WF.1007480251._hygCtx._hyg.20" of type [1], returning [98].
[100] the function of one explicit argument "x1._@.Init.WF.1007480251._hygCtx._hyg.20" of type [1], returning [99].
[101] [92] applied to [100].
[102] [101] applied to [100].
[103] [21] applied to [72].
[104] [103] applied to [22].
[105] [102] applied to [104].
[106] [21] applied to [47].
[107] [106] applied to [49].
[108] [105] applied to [107].
[109] [86] applied to [108].
[110] the constant Prod.Lex.right at universe levels (0, 0).
[111] [110] applied to [1].
[112] [111] applied to [1].
[113] [112] applied to [100].
[114] [113] applied to [100].
[115] [114] applied to [72].
[116] [115] applied to [22].
[117] [63] applied to [22].
[118] [117] applied to [71].
[119] [116] applied to [118].
[120] the constant Decidable.byContradiction.
[121] [97] applied to [118].
[122] [120] applied to [121].
[123] the constant Nat.decLt.
[124] [123] applied to [22].
[125] [124] applied to [118].
[126] [122] applied to [125].
[127] the constant Not.
[128] [127] applied to [121].
[129] [96] applied to [17].
[130] [63] applied to [17].
[131] [130] applied to [71].
[132] [129] applied to [131].
[133] [127] applied to [132].
[134] the constant Lean.Omega.Constraint.not_sat'_of_isImpossible.
[135] the constant Lean.Omega.Constraint.mk.
[136] the constant Option.some at universe levels (0).
[137] the constant Int.
[138] [136] applied to [137].
[139] [65] applied to [137].
[140] [139] applied to [67].
[141] the constant instOfNat.
[142] [141] applied to [67].
[143] [140] applied to [142].
[144] [138] applied to [143].
[145] [135] applied to [144].
[146] the natural number literal 0.
[147] [139] applied to [146].
[148] [141] applied to [146].
[149] [147] applied to [148].
[150] [138] applied to [149].
[151] [145] applied to [150].
[152] [134] applied to [151].
[153] the constant of_decide_eq_true.
[154] the constant Eq at universe levels (1).
[155] the constant Bool.
[156] [154] applied to [155].
[157] the constant Lean.Omega.Constraint.isImpossible.
[158] [157] applied to [151].
[159] [156] applied to [158].
[160] the constant Bool.true.
[161] [159] applied to [160].
[162] [153] applied to [161].
[163] the constant instDecidableEqBool.
[164] [163] applied to [158].
[165] [164] applied to [160].
[166] [162] applied to [165].
[167] the constant Decidable.decide.
[168] [167] applied to [161].
[169] [168] applied to [165].
[170] [156] applied to [169].
[171] [170] applied to [160].
[172] [86] applied to [171].
[173] the constant Eq.refl at universe levels (1).
[174] [173] applied to [155].
[175] [174] applied to [160].
[176] [172] applied to [175].
[177] [166] applied to [176].
[178] [152] applied to [177].
[179] the constant List.cons at universe levels (0).
[180] [179] applied to [137].
[181] [180] applied to [149].
[182] the constant List.nil at universe levels (0).
[183] [182] applied to [137].
[184] [181] applied to [183].
[185] [178] applied to [184].
[186] the constant Lean.Omega.Coeffs.ofList.
[187] the constant Nat.cast at universe levels (0).
[188] [187] applied to [137].
[189] the constant instNatCastInt.
[190] [188] applied to [189].
[191] [190] applied to [22].
[192] [180] applied to [191].
[193] [192] applied to [183].
[194] [186] applied to [193].
[195] [185] applied to [194].
[196] the constant Lean.Omega.tidy_sat.
[197] the constant Option.none at universe levels (0).
[198] [197] applied to [137].
[199] [145] applied to [198].
[200] [196] applied to [199].
[201] [200] applied to [184].
[202] [201] applied to [194].
[203] the constant Lean.Omega.Constraint.addInequality_sat.
[204] the constant Neg.neg at universe levels (0).
[205] [204] applied to [137].
[206] the constant Int.instNegInt.
[207] [205] applied to [206].
[208] [207] applied to [143].
[209] [203] applied to [208].
[210] [209] applied to [184].
[211] [210] applied to [194].
[212] the constant le_of_le_of_eq at universe levels (0).
[213] [212] applied to [137].
[214] [213] applied to [149].
[215] the constant HSub.hSub at universe levels (0, 0, 0).
[216] [215] applied to [137].
[217] [216] applied to [137].
[218] [217] applied to [137].
[219] the constant instHSub at universe levels (0).
[220] [219] applied to [137].
[221] the constant Int.instSub.
[222] [220] applied to [221].
[223] [218] applied to [222].
[224] [223] applied to [191].
[225] [190] applied to [118].
[226] [224] applied to [225].
[227] [214] applied to [226].
[228] the constant Lean.Omega.LinearCombo.eval.
[229] the constant Lean.Omega.LinearCombo.
[230] [215] applied to [229].
[231] [230] applied to [229].
[232] [231] applied to [229].
[233] [219] applied to [229].
[234] the constant Lean.Omega.LinearCombo.instSub.
[235] [233] applied to [234].
[236] [232] applied to [235].
[237] the constant Lean.Omega.LinearCombo.mk.
[238] [237] applied to [149].
[239] [180] applied to [143].
[240] [239] applied to [183].
[241] [238] applied to [240].
[242] [236] applied to [241].
[243] [237] applied to [143].
[244] [243] applied to [240].
[245] [242] applied to [244].
[246] [228] applied to [245].
[247] [246] applied to [194].
[248] [227] applied to [247].
[249] the constant Int.instLEInt.
[250] [248] applied to [249].
[251] the constant Int.sub_nonneg_of_le.
[252] [251] applied to [191].
[253] [252] applied to [225].
[254] the constant Lean.Omega.Int.ofNat_le_of_le.
[255] [254] applied to [118].
[256] [255] applied to [22].
[257] the constant Nat.le_of_not_lt.
[258] [257] applied to [22].
[259] [258] applied to [118].
[260] [259] applied to [17].
[261] [256] applied to [260].
[262] [253] applied to [261].
[263] [250] applied to [262].
[264] the constant Eq.trans at universe levels (1).
[265] [264] applied to [137].
[266] [265] applied to [226].
[267] the constant Lean.Omega.LinearCombo.coordinate.
[268] [66] applied to [146].
[269] [69] applied to [146].
[270] [268] applied to [269].
[271] [267] applied to [270].
[272] [228] applied to [271].
[273] [272] applied to [194].
[274] [223] applied to [273].
[275] [55] applied to [229].
[276] [275] applied to [229].
[277] [276] applied to [229].
[278] [59] applied to [229].
[279] the constant Lean.Omega.LinearCombo.instAdd.
[280] [278] applied to [279].
[281] [277] applied to [280].
[282] [281] applied to [241].
[283] [243] applied to [183].
[284] [282] applied to [283].
[285] [228] applied to [284].
[286] [285] applied to [194].
[287] [274] applied to [286].
[288] [266] applied to [287].
[289] [288] applied to [247].
[290] the constant Lean.Omega.Int.sub_congr.
[291] [290] applied to [191].
[292] [291] applied to [273].
[293] [292] applied to [225].
[294] [293] applied to [286].
[295] the constant Eq.symm at universe levels (1).
[296] [295] applied to [137].
[297] [296] applied to [273].
[298] [297] applied to [191].
[299] the constant Lean.Omega.LinearCombo.coordinate_eval_0.
[300] [299] applied to [191].
[301] [300] applied to [183].
[302] [298] applied to [301].
[303] [294] applied to [302].
[304] [265] applied to [225].
[305] [55] applied to [137].
[306] [305] applied to [137].
[307] [306] applied to [137].
[308] [59] applied to [137].
[309] the constant Int.instAdd.
[310] [308] applied to [309].
[311] [307] applied to [310].
[312] [311] applied to [191].
[313] [190] applied to [71].
[314] [312] applied to [313].
[315] [304] applied to [314].
[316] [315] applied to [286].
[317] the constant Int.natCast_add.
[318] [317] applied to [22].
[319] [318] applied to [71].
[320] [316] applied to [319].
[321] [265] applied to [314].
[322] [311] applied to [273].
[323] [228] applied to [283].
[324] [323] applied to [194].
[325] [322] applied to [324].
[326] [321] applied to [325].
[327] [326] applied to [286].
[328] the constant Lean.Omega.Int.add_congr.
[329] [328] applied to [191].
[330] [329] applied to [273].
[331] [330] applied to [313].
[332] [331] applied to [324].
[333] [332] applied to [302].
[334] [154] applied to [137].
[335] [334] applied to [313].
[336] [335] applied to [324].
[337] [86] applied to [336].
[338] [173] applied to [137].
[339] [338] applied to [313].
[340] [337] applied to [339].
[341] [333] applied to [340].
[342] [327] applied to [341].
[343] [296] applied to [286].
[344] [228] applied to [241].
[345] [344] applied to [194].
[346] [311] applied to [345].
[347] [346] applied to [324].
[348] [343] applied to [347].
[349] the constant Lean.Omega.LinearCombo.add_eval.
[350] [349] applied to [241].
[351] [350] applied to [283].
[352] [351] applied to [194].
[353] [348] applied to [352].
[354] [342] applied to [353].
[355] [320] applied to [354].
[356] [303] applied to [355].
[357] [289] applied to [356].
[358] [296] applied to [247].
[359] [223] applied to [345].
[360] [228] applied to [244].
[361] [360] applied to [194].
[362] [359] applied to [361].
[363] [358] applied to [362].
[364] the constant Lean.Omega.LinearCombo.sub_eval.
[365] [364] applied to [241].
[366] [365] applied to [244].
[367] [366] applied to [194].
[368] [363] applied to [367].
[369] [357] applied to [368].
[370] [263] applied to [369].
[371] [211] applied to [370].
[372] [202] applied to [371].
[373] [195] applied to [372].
[374] the function of one explicit argument "a._@._internal.0.Features.3103486730._hygCtx._hyg.416" of type [133], returning [373].
[375] the function of one explicit argument "m" of type [1], returning [374].
[376] [375] applied to [46].
[377] [376] applied to [17].
[378] the function of one explicit argument "a._@._internal.0.Features.3103486730._hygCtx._hyg.734" of type [128], returning [377].
[379] [126] applied to [378].
[380] [119] applied to [379].
[381] [109] applied to [380].
[382] [89] applied to [381].
[383] [75] applied to [382].
[384] [54] applied to [383].
[385] [40] applied to [384].
[386] [385] applied to [50].
[387] [86] applied to [386].
[388] [21] applied to [46].
[389] [388] applied to [383].
[390] [102] applied to [389].
[391] [390] applied to [107].
[392] [86] applied to [391].
[393] the constant Prod.Lex.left at universe levels (0, 0).
[394] [393] applied to [1].
[395] [394] applied to [1].
[396] [395] applied to [100].
[397] [396] applied to [100].
[398] [397] applied to [46].
[399] [398] applied to [383].
[400] [399] applied to [72].
[401] [400] applied to [118].
[402] [96] applied to [46].
[403] [402] applied to [72].
[404] [120] applied to [403].
[405] [123] applied to [46].
[406] [405] applied to [72].
[407] [404] applied to [406].
[408] [127] applied to [403].
[409] the variable bound 3 binders out (0 = nearest).
[410] [375] applied to [409].
[411] [410] applied to [17].
[412] the function of one explicit argument "a._@._internal.0.Features.3103486730._hygCtx._hyg.1055" of type [408], returning [411].
[413] [407] applied to [412].
[414] [401] applied to [413].
[415] [392] applied to [414].
[416] [387] applied to [415].
[417] the function of one explicit argument "x._@.Features.3103486730._hygCtx._hyg.95" of type [53], returning [416].
[418] the function of one explicit argument "n" of type [1], returning [417].
[419] the function of one explicit argument "m" of type [1], returning [418].
The value (proof or definition) of ack._unary._proof_5 is [419].
```

## Declaration `ack._unary._proof_3`

Axioms used: Quot.sound, propext.

```text
[1] the constant Nat.
[2] the constant invImage at universe levels (1, 1).
[3] the constant PSigma at universe levels (1, 1).
[4] [3] applied to [1].
[5] the function of one explicit argument "x._@.Init.Prelude.427477602._hygCtx._hyg.10" of type [1], returning [1].
[6] [4] applied to [5].
[7] [2] applied to [6].
[8] the constant Prod at universe levels (0, 0).
[9] [8] applied to [1].
[10] [9] applied to [1].
[11] [7] applied to [10].
[12] the constant PSigma.casesOn at universe levels (1, 1, 1).
[13] [12] applied to [1].
[14] [13] applied to [5].
[15] the function of one explicit argument "_x" of type [6], returning [10].
[16] [14] applied to [15].
[17] the variable bound 0 binders out (0 = nearest).
[18] [16] applied to [17].
[19] the constant Prod.mk at universe levels (0, 0).
[20] [19] applied to [1].
[21] [20] applied to [1].
[22] the variable bound 1 binders out (0 = nearest).
[23] [21] applied to [22].
[24] [23] applied to [17].
[25] the function of one explicit argument "a._@._internal._hyg.0" of type [1], returning [24].
[26] the function of one explicit argument "a._@._internal._hyg.0" of type [1], returning [25].
[27] [18] applied to [26].
[28] the function of one explicit argument "x._@.Features.3103486730._hygCtx._hyg.93" of type [6], returning [27].
[29] [11] applied to [28].
[30] the constant Prod.instWellFoundedRelation at universe levels (0, 0).
[31] [30] applied to [1].
[32] [31] applied to [1].
[33] the constant sizeOfWFRel at universe levels (1).
[34] [33] applied to [1].
[35] the constant instSizeOfNat.
[36] [34] applied to [35].
[37] [32] applied to [36].
[38] [37] applied to [36].
[39] [29] applied to [38].
[40] field number 0 (counting from 0) of the WellFoundedRelation structure [39].
[41] the constant PSigma.mk at universe levels (1, 1).
[42] [41] applied to [1].
[43] [42] applied to [5].
[44] the constant HAdd.hAdd at universe levels (0, 0, 0).
[45] [44] applied to [1].
[46] [45] applied to [1].
[47] [46] applied to [1].
[48] the constant instHAdd at universe levels (0).
[49] [48] applied to [1].
[50] the constant instAddNat.
[51] [49] applied to [50].
[52] [47] applied to [51].
[53] [52] applied to [22].
[54] the constant OfNat.ofNat at universe levels (0).
[55] [54] applied to [1].
[56] the natural number literal 1.
[57] [55] applied to [56].
[58] the constant instOfNatNat.
[59] [58] applied to [56].
[60] [57] applied to [59].
[61] [53] applied to [60].
[62] [43] applied to [61].
[63] [62] applied to [17].
[64] [40] applied to [63].
[65] the constant Nat.succ.
[66] [65] applied to [22].
[67] [43] applied to [66].
[68] [65] applied to [17].
[69] [67] applied to [68].
[70] [64] applied to [69].
[71] for every explicit argument "n" of type [1], the type [70].
[72] for every explicit argument "m" of type [1], the type [71].
The type (statement) of ack._unary._proof_3 is [72].
[73] the constant id at universe levels (0).
[74] [73] applied to [70].
[75] the constant Prod.Lex at universe levels (0, 0).
[76] [75] applied to [1].
[77] [76] applied to [1].
[78] the constant LT.lt at universe levels (0).
[79] [78] applied to [1].
[80] the constant instLTNat.
[81] [79] applied to [80].
[82] [81] applied to [22].
[83] [82] applied to [17].
[84] the function of one explicit argument "x2._@.Init.WF.1007480251._hygCtx._hyg.20" of type [1], returning [83].
[85] the function of one explicit argument "x1._@.Init.WF.1007480251._hygCtx._hyg.20" of type [1], returning [84].
[86] [77] applied to [85].
[87] [86] applied to [85].
[88] [21] applied to [61].
[89] [88] applied to [17].
[90] [87] applied to [89].
[91] [21] applied to [66].
[92] [91] applied to [68].
[93] [90] applied to [92].
[94] [73] applied to [93].
[95] the constant Prod.Lex.right at universe levels (0, 0).
[96] [95] applied to [1].
[97] [96] applied to [1].
[98] [97] applied to [85].
[99] [98] applied to [85].
[100] [99] applied to [61].
[101] [100] applied to [17].
[102] [52] applied to [17].
[103] [102] applied to [60].
[104] [101] applied to [103].
[105] the constant Decidable.byContradiction.
[106] [81] applied to [17].
[107] [106] applied to [103].
[108] [105] applied to [107].
[109] the constant Nat.decLt.
[110] [109] applied to [17].
[111] [110] applied to [103].
[112] [108] applied to [111].
[113] the constant Not.
[114] [113] applied to [107].
[115] the constant Lean.Omega.Constraint.not_sat'_of_isImpossible.
[116] the constant Lean.Omega.Constraint.mk.
[117] the constant Option.some at universe levels (0).
[118] the constant Int.
[119] [117] applied to [118].
[120] [54] applied to [118].
[121] [120] applied to [56].
[122] the constant instOfNat.
[123] [122] applied to [56].
[124] [121] applied to [123].
[125] [119] applied to [124].
[126] [116] applied to [125].
[127] the natural number literal 0.
[128] [120] applied to [127].
[129] [122] applied to [127].
[130] [128] applied to [129].
[131] [119] applied to [130].
[132] [126] applied to [131].
[133] [115] applied to [132].
[134] the constant of_decide_eq_true.
[135] the constant Eq at universe levels (1).
[136] the constant Bool.
[137] [135] applied to [136].
[138] the constant Lean.Omega.Constraint.isImpossible.
[139] [138] applied to [132].
[140] [137] applied to [139].
[141] the constant Bool.true.
[142] [140] applied to [141].
[143] [134] applied to [142].
[144] the constant instDecidableEqBool.
[145] [144] applied to [139].
[146] [145] applied to [141].
[147] [143] applied to [146].
[148] the constant Decidable.decide.
[149] [148] applied to [142].
[150] [149] applied to [146].
[151] [137] applied to [150].
[152] [151] applied to [141].
[153] [73] applied to [152].
[154] the constant Eq.refl at universe levels (1).
[155] [154] applied to [136].
[156] [155] applied to [141].
[157] [153] applied to [156].
[158] [147] applied to [157].
[159] [133] applied to [158].
[160] the constant List.cons at universe levels (0).
[161] [160] applied to [118].
[162] [161] applied to [130].
[163] the constant List.nil at universe levels (0).
[164] [163] applied to [118].
[165] [162] applied to [164].
[166] [159] applied to [165].
[167] the constant Lean.Omega.Coeffs.ofList.
[168] the constant Nat.cast at universe levels (0).
[169] [168] applied to [118].
[170] the constant instNatCastInt.
[171] [169] applied to [170].
[172] [171] applied to [22].
[173] [161] applied to [172].
[174] [173] applied to [164].
[175] [167] applied to [174].
[176] [166] applied to [175].
[177] the constant Lean.Omega.tidy_sat.
[178] the constant Option.none at universe levels (0).
[179] [178] applied to [118].
[180] [126] applied to [179].
[181] [177] applied to [180].
[182] [181] applied to [165].
[183] [182] applied to [175].
[184] the constant Lean.Omega.Constraint.addInequality_sat.
[185] the constant Neg.neg at universe levels (0).
[186] [185] applied to [118].
[187] the constant Int.instNegInt.
[188] [186] applied to [187].
[189] [188] applied to [124].
[190] [184] applied to [189].
[191] [190] applied to [165].
[192] [191] applied to [175].
[193] the constant le_of_le_of_eq at universe levels (0).
[194] [193] applied to [118].
[195] [194] applied to [130].
[196] the constant HSub.hSub at universe levels (0, 0, 0).
[197] [196] applied to [118].
[198] [197] applied to [118].
[199] [198] applied to [118].
[200] the constant instHSub at universe levels (0).
[201] [200] applied to [118].
[202] the constant Int.instSub.
[203] [201] applied to [202].
[204] [199] applied to [203].
[205] [204] applied to [172].
[206] [171] applied to [61].
[207] [205] applied to [206].
[208] [195] applied to [207].
[209] the constant Lean.Omega.LinearCombo.eval.
[210] the constant Lean.Omega.LinearCombo.
[211] [196] applied to [210].
[212] [211] applied to [210].
[213] [212] applied to [210].
[214] [200] applied to [210].
[215] the constant Lean.Omega.LinearCombo.instSub.
[216] [214] applied to [215].
[217] [213] applied to [216].
[218] the constant Lean.Omega.LinearCombo.mk.
[219] [218] applied to [130].
[220] [161] applied to [124].
[221] [220] applied to [164].
[222] [219] applied to [221].
[223] [217] applied to [222].
[224] [218] applied to [124].
[225] [224] applied to [221].
[226] [223] applied to [225].
[227] [209] applied to [226].
[228] [227] applied to [175].
[229] [208] applied to [228].
[230] the constant Int.instLEInt.
[231] [229] applied to [230].
[232] the constant Int.sub_nonneg_of_le.
[233] [232] applied to [172].
[234] [233] applied to [206].
[235] the constant Lean.Omega.Int.ofNat_le_of_le.
[236] [235] applied to [61].
[237] [236] applied to [22].
[238] the constant Nat.le_of_not_lt.
[239] [238] applied to [22].
[240] [239] applied to [61].
[241] [240] applied to [17].
[242] [237] applied to [241].
[243] [234] applied to [242].
[244] [231] applied to [243].
[245] the constant Eq.trans at universe levels (1).
[246] [245] applied to [118].
[247] [246] applied to [207].
[248] the constant Lean.Omega.LinearCombo.coordinate.
[249] [55] applied to [127].
[250] [58] applied to [127].
[251] [249] applied to [250].
[252] [248] applied to [251].
[253] [209] applied to [252].
[254] [253] applied to [175].
[255] [204] applied to [254].
[256] [44] applied to [210].
[257] [256] applied to [210].
[258] [257] applied to [210].
[259] [48] applied to [210].
[260] the constant Lean.Omega.LinearCombo.instAdd.
[261] [259] applied to [260].
[262] [258] applied to [261].
[263] [262] applied to [222].
[264] [224] applied to [164].
[265] [263] applied to [264].
[266] [209] applied to [265].
[267] [266] applied to [175].
[268] [255] applied to [267].
[269] [247] applied to [268].
[270] [269] applied to [228].
[271] the constant Lean.Omega.Int.sub_congr.
[272] [271] applied to [172].
[273] [272] applied to [254].
[274] [273] applied to [206].
[275] [274] applied to [267].
[276] the constant Eq.symm at universe levels (1).
[277] [276] applied to [118].
[278] [277] applied to [254].
[279] [278] applied to [172].
[280] the constant Lean.Omega.LinearCombo.coordinate_eval_0.
[281] [280] applied to [172].
[282] [281] applied to [164].
[283] [279] applied to [282].
[284] [275] applied to [283].
[285] [246] applied to [206].
[286] [44] applied to [118].
[287] [286] applied to [118].
[288] [287] applied to [118].
[289] [48] applied to [118].
[290] the constant Int.instAdd.
[291] [289] applied to [290].
[292] [288] applied to [291].
[293] [292] applied to [172].
[294] [171] applied to [60].
[295] [293] applied to [294].
[296] [285] applied to [295].
[297] [296] applied to [267].
[298] the constant Int.natCast_add.
[299] [298] applied to [22].
[300] [299] applied to [60].
[301] [297] applied to [300].
[302] [246] applied to [295].
[303] [292] applied to [254].
[304] [209] applied to [264].
[305] [304] applied to [175].
[306] [303] applied to [305].
[307] [302] applied to [306].
[308] [307] applied to [267].
[309] the constant Lean.Omega.Int.add_congr.
[310] [309] applied to [172].
[311] [310] applied to [254].
[312] [311] applied to [294].
[313] [312] applied to [305].
[314] [313] applied to [283].
[315] [135] applied to [118].
[316] [315] applied to [294].
[317] [316] applied to [305].
[318] [73] applied to [317].
[319] [154] applied to [118].
[320] [319] applied to [294].
[321] [318] applied to [320].
[322] [314] applied to [321].
[323] [308] applied to [322].
[324] [277] applied to [267].
[325] [209] applied to [222].
[326] [325] applied to [175].
[327] [292] applied to [326].
[328] [327] applied to [305].
[329] [324] applied to [328].
[330] the constant Lean.Omega.LinearCombo.add_eval.
[331] [330] applied to [222].
[332] [331] applied to [264].
[333] [332] applied to [175].
[334] [329] applied to [333].
[335] [323] applied to [334].
[336] [301] applied to [335].
[337] [284] applied to [336].
[338] [270] applied to [337].
[339] [277] applied to [228].
[340] [204] applied to [326].
[341] [209] applied to [225].
[342] [341] applied to [175].
[343] [340] applied to [342].
[344] [339] applied to [343].
[345] the constant Lean.Omega.LinearCombo.sub_eval.
[346] [345] applied to [222].
[347] [346] applied to [225].
[348] [347] applied to [175].
[349] [344] applied to [348].
[350] [338] applied to [349].
[351] [244] applied to [350].
[352] [192] applied to [351].
[353] [183] applied to [352].
[354] [176] applied to [353].
[355] the function of one explicit argument "a._@._internal.0.Features.3103486730._hygCtx._hyg.416" of type [114], returning [354].
[356] the function of one explicit argument "m" of type [1], returning [355].
[357] [356] applied to [22].
[358] [357] applied to [17].
[359] the function of one explicit argument "a._@._internal.0.Features.3103486730._hygCtx._hyg.416" of type [114], returning [358].
[360] [112] applied to [359].
[361] [104] applied to [360].
[362] [94] applied to [361].
[363] [74] applied to [362].
[364] the function of one explicit argument "n" of type [1], returning [363].
[365] the function of one explicit argument "m" of type [1], returning [364].
The value (proof or definition) of ack._unary._proof_3 is [365].
```

## Declaration `ack._unary._proof_2`

Axioms used: Quot.sound, propext.

```text
[1] the constant Nat.
[2] the constant invImage at universe levels (1, 1).
[3] the constant PSigma at universe levels (1, 1).
[4] [3] applied to [1].
[5] the function of one explicit argument "x._@.Init.Prelude.427477602._hygCtx._hyg.10" of type [1], returning [1].
[6] [4] applied to [5].
[7] [2] applied to [6].
[8] the constant Prod at universe levels (0, 0).
[9] [8] applied to [1].
[10] [9] applied to [1].
[11] [7] applied to [10].
[12] the constant PSigma.casesOn at universe levels (1, 1, 1).
[13] [12] applied to [1].
[14] [13] applied to [5].
[15] the function of one explicit argument "_x" of type [6], returning [10].
[16] [14] applied to [15].
[17] the variable bound 0 binders out (0 = nearest).
[18] [16] applied to [17].
[19] the constant Prod.mk at universe levels (0, 0).
[20] [19] applied to [1].
[21] [20] applied to [1].
[22] the variable bound 1 binders out (0 = nearest).
[23] [21] applied to [22].
[24] [23] applied to [17].
[25] the function of one explicit argument "a._@._internal._hyg.0" of type [1], returning [24].
[26] the function of one explicit argument "a._@._internal._hyg.0" of type [1], returning [25].
[27] [18] applied to [26].
[28] the function of one explicit argument "x._@.Features.3103486730._hygCtx._hyg.93" of type [6], returning [27].
[29] [11] applied to [28].
[30] the constant Prod.instWellFoundedRelation at universe levels (0, 0).
[31] [30] applied to [1].
[32] [31] applied to [1].
[33] the constant sizeOfWFRel at universe levels (1).
[34] [33] applied to [1].
[35] the constant instSizeOfNat.
[36] [34] applied to [35].
[37] [32] applied to [36].
[38] [37] applied to [36].
[39] [29] applied to [38].
[40] field number 0 (counting from 0) of the WellFoundedRelation structure [39].
[41] the constant PSigma.mk at universe levels (1, 1).
[42] [41] applied to [1].
[43] [42] applied to [5].
[44] [43] applied to [17].
[45] the constant OfNat.ofNat at universe levels (0).
[46] [45] applied to [1].
[47] the natural number literal 1.
[48] [46] applied to [47].
[49] the constant instOfNatNat.
[50] [49] applied to [47].
[51] [48] applied to [50].
[52] [44] applied to [51].
[53] [40] applied to [52].
[54] the constant Nat.succ.
[55] [54] applied to [17].
[56] [43] applied to [55].
[57] the natural number literal 0.
[58] [46] applied to [57].
[59] [49] applied to [57].
[60] [58] applied to [59].
[61] [56] applied to [60].
[62] [53] applied to [61].
[63] for every explicit argument "m" of type [1], the type [62].
The type (statement) of ack._unary._proof_2 is [63].
[64] the constant id at universe levels (0).
[65] [64] applied to [62].
[66] the constant Prod.Lex at universe levels (0, 0).
[67] [66] applied to [1].
[68] [67] applied to [1].
[69] the constant LT.lt at universe levels (0).
[70] [69] applied to [1].
[71] the constant instLTNat.
[72] [70] applied to [71].
[73] [72] applied to [22].
[74] [73] applied to [17].
[75] the function of one explicit argument "x2._@.Init.WF.1007480251._hygCtx._hyg.20" of type [1], returning [74].
[76] the function of one explicit argument "x1._@.Init.WF.1007480251._hygCtx._hyg.20" of type [1], returning [75].
[77] [68] applied to [76].
[78] [77] applied to [76].
[79] [21] applied to [17].
[80] [79] applied to [51].
[81] [78] applied to [80].
[82] [21] applied to [55].
[83] [82] applied to [60].
[84] [81] applied to [83].
[85] [64] applied to [84].
[86] the constant Prod.Lex.left at universe levels (0, 0).
[87] [86] applied to [1].
[88] [87] applied to [1].
[89] [88] applied to [76].
[90] [89] applied to [76].
[91] [90] applied to [17].
[92] [91] applied to [51].
[93] the constant HAdd.hAdd at universe levels (0, 0, 0).
[94] [93] applied to [1].
[95] [94] applied to [1].
[96] [95] applied to [1].
[97] the constant instHAdd at universe levels (0).
[98] [97] applied to [1].
[99] the constant instAddNat.
[100] [98] applied to [99].
[101] [96] applied to [100].
[102] [101] applied to [17].
[103] [102] applied to [51].
[104] [92] applied to [103].
[105] [104] applied to [60].
[106] the constant Decidable.byContradiction.
[107] [72] applied to [17].
[108] [107] applied to [103].
[109] [106] applied to [108].
[110] the constant Nat.decLt.
[111] [110] applied to [17].
[112] [111] applied to [103].
[113] [109] applied to [112].
[114] the constant Not.
[115] [114] applied to [108].
[116] the constant Lean.Omega.Constraint.not_sat'_of_isImpossible.
[117] the constant Lean.Omega.Constraint.mk.
[118] the constant Option.some at universe levels (0).
[119] the constant Int.
[120] [118] applied to [119].
[121] [45] applied to [119].
[122] [121] applied to [47].
[123] the constant instOfNat.
[124] [123] applied to [47].
[125] [122] applied to [124].
[126] [120] applied to [125].
[127] [117] applied to [126].
[128] [121] applied to [57].
[129] [123] applied to [57].
[130] [128] applied to [129].
[131] [120] applied to [130].
[132] [127] applied to [131].
[133] [116] applied to [132].
[134] the constant of_decide_eq_true.
[135] the constant Eq at universe levels (1).
[136] the constant Bool.
[137] [135] applied to [136].
[138] the constant Lean.Omega.Constraint.isImpossible.
[139] [138] applied to [132].
[140] [137] applied to [139].
[141] the constant Bool.true.
[142] [140] applied to [141].
[143] [134] applied to [142].
[144] the constant instDecidableEqBool.
[145] [144] applied to [139].
[146] [145] applied to [141].
[147] [143] applied to [146].
[148] the constant Decidable.decide.
[149] [148] applied to [142].
[150] [149] applied to [146].
[151] [137] applied to [150].
[152] [151] applied to [141].
[153] [64] applied to [152].
[154] the constant Eq.refl at universe levels (1).
[155] [154] applied to [136].
[156] [155] applied to [141].
[157] [153] applied to [156].
[158] [147] applied to [157].
[159] [133] applied to [158].
[160] the constant List.cons at universe levels (0).
[161] [160] applied to [119].
[162] [161] applied to [130].
[163] the constant List.nil at universe levels (0).
[164] [163] applied to [119].
[165] [162] applied to [164].
[166] [159] applied to [165].
[167] the constant Lean.Omega.Coeffs.ofList.
[168] the constant Nat.cast at universe levels (0).
[169] [168] applied to [119].
[170] the constant instNatCastInt.
[171] [169] applied to [170].
[172] [171] applied to [22].
[173] [161] applied to [172].
[174] [173] applied to [164].
[175] [167] applied to [174].
[176] [166] applied to [175].
[177] the constant Lean.Omega.tidy_sat.
[178] the constant Option.none at universe levels (0).
[179] [178] applied to [119].
[180] [127] applied to [179].
[181] [177] applied to [180].
[182] [181] applied to [165].
[183] [182] applied to [175].
[184] the constant Lean.Omega.Constraint.addInequality_sat.
[185] the constant Neg.neg at universe levels (0).
[186] [185] applied to [119].
[187] the constant Int.instNegInt.
[188] [186] applied to [187].
[189] [188] applied to [125].
[190] [184] applied to [189].
[191] [190] applied to [165].
[192] [191] applied to [175].
[193] the constant le_of_le_of_eq at universe levels (0).
[194] [193] applied to [119].
[195] [194] applied to [130].
[196] the constant HSub.hSub at universe levels (0, 0, 0).
[197] [196] applied to [119].
[198] [197] applied to [119].
[199] [198] applied to [119].
[200] the constant instHSub at universe levels (0).
[201] [200] applied to [119].
[202] the constant Int.instSub.
[203] [201] applied to [202].
[204] [199] applied to [203].
[205] [204] applied to [172].
[206] [101] applied to [22].
[207] [206] applied to [51].
[208] [171] applied to [207].
[209] [205] applied to [208].
[210] [195] applied to [209].
[211] the constant Lean.Omega.LinearCombo.eval.
[212] the constant Lean.Omega.LinearCombo.
[213] [196] applied to [212].
[214] [213] applied to [212].
[215] [214] applied to [212].
[216] [200] applied to [212].
[217] the constant Lean.Omega.LinearCombo.instSub.
[218] [216] applied to [217].
[219] [215] applied to [218].
[220] the constant Lean.Omega.LinearCombo.mk.
[221] [220] applied to [130].
[222] [161] applied to [125].
[223] [222] applied to [164].
[224] [221] applied to [223].
[225] [219] applied to [224].
[226] [220] applied to [125].
[227] [226] applied to [223].
[228] [225] applied to [227].
[229] [211] applied to [228].
[230] [229] applied to [175].
[231] [210] applied to [230].
[232] the constant Int.instLEInt.
[233] [231] applied to [232].
[234] the constant Int.sub_nonneg_of_le.
[235] [234] applied to [172].
[236] [235] applied to [208].
[237] the constant Lean.Omega.Int.ofNat_le_of_le.
[238] [237] applied to [207].
[239] [238] applied to [22].
[240] the constant Nat.le_of_not_lt.
[241] [240] applied to [22].
[242] [241] applied to [207].
[243] [242] applied to [17].
[244] [239] applied to [243].
[245] [236] applied to [244].
[246] [233] applied to [245].
[247] the constant Eq.trans at universe levels (1).
[248] [247] applied to [119].
[249] [248] applied to [209].
[250] the constant Lean.Omega.LinearCombo.coordinate.
[251] [250] applied to [60].
[252] [211] applied to [251].
[253] [252] applied to [175].
[254] [204] applied to [253].
[255] [93] applied to [212].
[256] [255] applied to [212].
[257] [256] applied to [212].
[258] [97] applied to [212].
[259] the constant Lean.Omega.LinearCombo.instAdd.
[260] [258] applied to [259].
[261] [257] applied to [260].
[262] [261] applied to [224].
[263] [226] applied to [164].
[264] [262] applied to [263].
[265] [211] applied to [264].
[266] [265] applied to [175].
[267] [254] applied to [266].
[268] [249] applied to [267].
[269] [268] applied to [230].
[270] the constant Lean.Omega.Int.sub_congr.
[271] [270] applied to [172].
[272] [271] applied to [253].
[273] [272] applied to [208].
[274] [273] applied to [266].
[275] the constant Eq.symm at universe levels (1).
[276] [275] applied to [119].
[277] [276] applied to [253].
[278] [277] applied to [172].
[279] the constant Lean.Omega.LinearCombo.coordinate_eval_0.
[280] [279] applied to [172].
[281] [280] applied to [164].
[282] [278] applied to [281].
[283] [274] applied to [282].
[284] [248] applied to [208].
[285] [93] applied to [119].
[286] [285] applied to [119].
[287] [286] applied to [119].
[288] [97] applied to [119].
[289] the constant Int.instAdd.
[290] [288] applied to [289].
[291] [287] applied to [290].
[292] [291] applied to [172].
[293] [171] applied to [51].
[294] [292] applied to [293].
[295] [284] applied to [294].
[296] [295] applied to [266].
[297] the constant Int.natCast_add.
[298] [297] applied to [22].
[299] [298] applied to [51].
[300] [296] applied to [299].
[301] [248] applied to [294].
[302] [291] applied to [253].
[303] [211] applied to [263].
[304] [303] applied to [175].
[305] [302] applied to [304].
[306] [301] applied to [305].
[307] [306] applied to [266].
[308] the constant Lean.Omega.Int.add_congr.
[309] [308] applied to [172].
[310] [309] applied to [253].
[311] [310] applied to [293].
[312] [311] applied to [304].
[313] [312] applied to [282].
[314] [135] applied to [119].
[315] [314] applied to [293].
[316] [315] applied to [304].
[317] [64] applied to [316].
[318] [154] applied to [119].
[319] [318] applied to [293].
[320] [317] applied to [319].
[321] [313] applied to [320].
[322] [307] applied to [321].
[323] [276] applied to [266].
[324] [211] applied to [224].
[325] [324] applied to [175].
[326] [291] applied to [325].
[327] [326] applied to [304].
[328] [323] applied to [327].
[329] the constant Lean.Omega.LinearCombo.add_eval.
[330] [329] applied to [224].
[331] [330] applied to [263].
[332] [331] applied to [175].
[333] [328] applied to [332].
[334] [322] applied to [333].
[335] [300] applied to [334].
[336] [283] applied to [335].
[337] [269] applied to [336].
[338] [276] applied to [230].
[339] [204] applied to [325].
[340] [211] applied to [227].
[341] [340] applied to [175].
[342] [339] applied to [341].
[343] [338] applied to [342].
[344] the constant Lean.Omega.LinearCombo.sub_eval.
[345] [344] applied to [224].
[346] [345] applied to [227].
[347] [346] applied to [175].
[348] [343] applied to [347].
[349] [337] applied to [348].
[350] [246] applied to [349].
[351] [192] applied to [350].
[352] [183] applied to [351].
[353] [176] applied to [352].
[354] the function of one explicit argument "a._@._internal.0.Features.3103486730._hygCtx._hyg.416" of type [115], returning [353].
[355] the function of one explicit argument "m" of type [1], returning [354].
[356] [355] applied to [22].
[357] [356] applied to [17].
[358] the function of one explicit argument "a._@._internal.0.Features.3103486730._hygCtx._hyg.416" of type [115], returning [357].
[359] [113] applied to [358].
[360] [105] applied to [359].
[361] [85] applied to [360].
[362] [65] applied to [361].
[363] the function of one explicit argument "m" of type [1], returning [362].
The value (proof or definition) of ack._unary._proof_2 is [363].
```

## Declaration `ack.match_1`

Axioms used: none.

Universe parameters: u_1.

```text
[1] the constant Nat.
[2] the universe Sort u_1.
[3] for every explicit argument "x._@.Init.Prelude.427477602._hygCtx.10.Init.Prelude.427477602._hygCtx._hyg.21" of type [1], the type [2].
[4] for every explicit argument "x._@.Init.Prelude.2075127268._hygCtx.13.Init.Prelude.2075127268._hygCtx._hyg.32" of type [1], the type [3].
[5] the variable bound 3 binders out (0 = nearest).
[6] the constant OfNat.ofNat at universe levels (0).
[7] [6] applied to [1].
[8] the natural number literal 0.
[9] [7] applied to [8].
[10] the constant instOfNatNat.
[11] [10] applied to [8].
[12] [9] applied to [11].
[13] [5] applied to [12].
[14] the variable bound 0 binders out (0 = nearest).
[15] [13] applied to [14].
[16] for every explicit argument "x._@.Init.Prelude.342371235._hygCtx._hyg.38" of type [1], the type [15].
[17] the variable bound 4 binders out (0 = nearest).
[18] the constant Nat.succ.
[19] [18] applied to [14].
[20] [17] applied to [19].
[21] [20] applied to [12].
[22] for every explicit argument "m" of type [1], the type [21].
[23] the variable bound 6 binders out (0 = nearest).
[24] the variable bound 1 binders out (0 = nearest).
[25] [18] applied to [24].
[26] [23] applied to [25].
[27] [26] applied to [19].
[28] for every explicit argument "m" of type [1], the type [27].
[29] for every explicit argument "n" of type [1], the type [28].
[30] the variable bound 5 binders out (0 = nearest).
[31] [30] applied to [17].
[32] [31] applied to [5].
[33] for every explicit argument "h_3" of type [29], the type [32].
[34] for every explicit argument "h_2" of type [22], the type [33].
[35] for every explicit argument "h_1" of type [16], the type [34].
[36] for every explicit argument "x._@.Features.3103486730._hygCtx.8.Features.3103486730._hygCtx._hyg.29" of type [1], the type [35].
[37] for every explicit argument "x._@.Features.3103486730._hygCtx.7.Features.3103486730._hygCtx._hyg.26" of type [1], the type [36].
[38] for every explicit argument "motive" of type [4], the type [37].
The type (statement) of ack.match_1 is [38].
[39] the constant Nat.casesOn at universe levels (u_1).
[40] [23] applied to [14].
[41] [40] applied to [17].
[42] the function of one explicit argument "x" of type [1], returning [41].
[43] [39] applied to [42].
[44] [43] applied to [17].
[45] the variable bound 2 binders out (0 = nearest).
[46] [45] applied to [5].
[47] [44] applied to [46].
[48] the variable bound 7 binders out (0 = nearest).
[49] [48] applied to [25].
[50] [49] applied to [14].
[51] the function of one explicit argument "x" of type [1], returning [50].
[52] [39] applied to [51].
[53] [52] applied to [17].
[54] [45] applied to [14].
[55] [53] applied to [54].
[56] [45] applied to [24].
[57] [56] applied to [14].
[58] the function of one explicit argument "n._@.Init.Prelude.1907163184._hygCtx._hyg.68" of type [1], returning [57].
[59] [55] applied to [58].
[60] the function of one explicit argument "n._@.Init.Prelude.1907163184._hygCtx._hyg.67" of type [1], returning [59].
[61] [47] applied to [60].
[62] the function of one explicit argument "h_3" of type [29], returning [61].
[63] the function of one explicit argument "h_2" of type [22], returning [62].
[64] the function of one explicit argument "h_1" of type [16], returning [63].
[65] the function of one explicit argument "x._@.Features.3103486730._hygCtx.8.Features.3103486730._hygCtx._hyg.29" of type [1], returning [64].
[66] the function of one explicit argument "x._@.Features.3103486730._hygCtx.7.Features.3103486730._hygCtx._hyg.26" of type [1], returning [65].
[67] the function of one explicit argument "motive" of type [4], returning [66].
The value (proof or definition) of ack.match_1 is [67].
```

## Declaration `ack._unary._proof_1`

Axioms used: none.

```text
[1] the constant WellFounded at universe levels (1).
[2] the constant PSigma at universe levels (1, 1).
[3] the constant Nat.
[4] [2] applied to [3].
[5] the function of one explicit argument "x._@.Init.Prelude.427477602._hygCtx._hyg.10" of type [3], returning [3].
[6] [4] applied to [5].
[7] [1] applied to [6].
[8] the constant invImage at universe levels (1, 1).
[9] [8] applied to [6].
[10] the constant Prod at universe levels (0, 0).
[11] [10] applied to [3].
[12] [11] applied to [3].
[13] [9] applied to [12].
[14] the constant PSigma.casesOn at universe levels (1, 1, 1).
[15] [14] applied to [3].
[16] [15] applied to [5].
[17] the function of one explicit argument "_x" of type [6], returning [12].
[18] [16] applied to [17].
[19] the variable bound 0 binders out (0 = nearest).
[20] [18] applied to [19].
[21] the constant Prod.mk at universe levels (0, 0).
[22] [21] applied to [3].
[23] [22] applied to [3].
[24] the variable bound 1 binders out (0 = nearest).
[25] [23] applied to [24].
[26] [25] applied to [19].
[27] the function of one explicit argument "a._@._internal._hyg.0" of type [3], returning [26].
[28] the function of one explicit argument "a._@._internal._hyg.0" of type [3], returning [27].
[29] [20] applied to [28].
[30] the function of one explicit argument "x._@.Features.3103486730._hygCtx._hyg.93" of type [6], returning [29].
[31] [13] applied to [30].
[32] the constant Prod.instWellFoundedRelation at universe levels (0, 0).
[33] [32] applied to [3].
[34] [33] applied to [3].
[35] the constant sizeOfWFRel at universe levels (1).
[36] [35] applied to [3].
[37] the constant instSizeOfNat.
[38] [36] applied to [37].
[39] [34] applied to [38].
[40] [39] applied to [38].
[41] [31] applied to [40].
[42] field number 0 (counting from 0) of the WellFoundedRelation structure [41].
[43] [7] applied to [42].
The type (statement) of ack._unary._proof_1 is [43].
[44] the constant Lean.opaqueId at universe levels (0).
[45] [44] applied to [43].
[46] field number 1 (counting from 0) of the WellFoundedRelation structure [41].
[47] [45] applied to [46].
The value (proof or definition) of ack._unary._proof_1 is [47].
```

## Declaration `gcd'._unary._proof_1`

Axioms used: none.

```text
[1] the constant Nat.
[2] the constant Not.
[3] the constant Eq at universe levels (1).
[4] [3] applied to [1].
[5] the variable bound 0 binders out (0 = nearest).
[6] [4] applied to [5].
[7] the constant OfNat.ofNat at universe levels (0).
[8] [7] applied to [1].
[9] the natural number literal 0.
[10] [8] applied to [9].
[11] the constant instOfNatNat.
[12] [11] applied to [9].
[13] [10] applied to [12].
[14] [6] applied to [13].
[15] [2] applied to [14].
[16] the constant InvImage at universe levels (1, 1).
[17] the constant PSigma at universe levels (1, 1).
[18] [17] applied to [1].
[19] the function of one explicit argument "x._@.Init.Prelude.427477602._hygCtx._hyg.10" of type [1], returning [1].
[20] [18] applied to [19].
[21] [16] applied to [20].
[22] [21] applied to [1].
[23] the constant LT.lt at universe levels (0).
[24] [23] applied to [1].
[25] the constant instLTNat.
[26] [24] applied to [25].
[27] the variable bound 1 binders out (0 = nearest).
[28] [26] applied to [27].
[29] [28] applied to [5].
[30] the function of one explicit argument "x2._@.Init.WF.1007480251._hygCtx._hyg.20" of type [1], returning [29].
[31] the function of one explicit argument "x1._@.Init.WF.1007480251._hygCtx._hyg.20" of type [1], returning [30].
[32] [22] applied to [31].
[33] the constant PSigma.casesOn at universe levels (1, 1, 1).
[34] [33] applied to [1].
[35] [34] applied to [19].
[36] the function of one explicit argument "_x" of type [20], returning [1].
[37] [35] applied to [36].
[38] [37] applied to [5].
[39] the function of one explicit argument "a" of type [1], returning [5].
[40] the function of one explicit argument "a" of type [1], returning [39].
[41] [38] applied to [40].
[42] the function of one explicit argument "x._@.Features.163708582._hygCtx._hyg.37" of type [20], returning [41].
[43] [32] applied to [42].
[44] the constant PSigma.mk at universe levels (1, 1).
[45] [44] applied to [1].
[46] [45] applied to [19].
[47] [46] applied to [27].
[48] the constant HMod.hMod at universe levels (0, 0, 0).
[49] [48] applied to [1].
[50] [49] applied to [1].
[51] [50] applied to [1].
[52] the constant instHMod at universe levels (0).
[53] [52] applied to [1].
[54] the constant Nat.instMod.
[55] [53] applied to [54].
[56] [51] applied to [55].
[57] the variable bound 2 binders out (0 = nearest).
[58] [56] applied to [57].
[59] [58] applied to [27].
[60] [47] applied to [59].
[61] [43] applied to [60].
[62] [46] applied to [57].
[63] [62] applied to [27].
[64] [61] applied to [63].
[65] for every explicit argument "h" of type [15], the type [64].
[66] for every explicit argument "b" of type [1], the type [65].
[67] for every explicit argument "a" of type [1], the type [66].
The type (statement) of gcd'._unary._proof_1 is [67].
[68] the constant id at universe levels (0).
[69] [68] applied to [64].
[70] the constant Nat.mod_lt.
[71] [70] applied to [57].
[72] [71] applied to [27].
[73] the constant Nat.pos_of_ne_zero.
[74] [73] applied to [27].
[75] [74] applied to [5].
[76] [72] applied to [75].
[77] [69] applied to [76].
[78] the function of one explicit argument "h" of type [15], returning [77].
[79] the function of one explicit argument "b" of type [1], returning [78].
[80] the function of one explicit argument "a" of type [1], returning [79].
The value (proof or definition) of gcd'._unary._proof_1 is [80].
```

## Declaration `ack._unary._proof_4`

Axioms used: Quot.sound, propext.

```text
[1] the constant Nat.
[2] the constant invImage at universe levels (1, 1).
[3] the constant PSigma at universe levels (1, 1).
[4] [3] applied to [1].
[5] the function of one explicit argument "x._@.Init.Prelude.427477602._hygCtx._hyg.10" of type [1], returning [1].
[6] [4] applied to [5].
[7] [2] applied to [6].
[8] the constant Prod at universe levels (0, 0).
[9] [8] applied to [1].
[10] [9] applied to [1].
[11] [7] applied to [10].
[12] the constant PSigma.casesOn at universe levels (1, 1, 1).
[13] [12] applied to [1].
[14] [13] applied to [5].
[15] the function of one explicit argument "_x" of type [6], returning [10].
[16] [14] applied to [15].
[17] the variable bound 0 binders out (0 = nearest).
[18] [16] applied to [17].
[19] the constant Prod.mk at universe levels (0, 0).
[20] [19] applied to [1].
[21] [20] applied to [1].
[22] the variable bound 1 binders out (0 = nearest).
[23] [21] applied to [22].
[24] [23] applied to [17].
[25] the function of one explicit argument "a._@._internal._hyg.0" of type [1], returning [24].
[26] the function of one explicit argument "a._@._internal._hyg.0" of type [1], returning [25].
[27] [18] applied to [26].
[28] the function of one explicit argument "x._@.Features.3103486730._hygCtx._hyg.93" of type [6], returning [27].
[29] [11] applied to [28].
[30] the constant Prod.instWellFoundedRelation at universe levels (0, 0).
[31] [30] applied to [1].
[32] [31] applied to [1].
[33] the constant sizeOfWFRel at universe levels (1).
[34] [33] applied to [1].
[35] the constant instSizeOfNat.
[36] [34] applied to [35].
[37] [32] applied to [36].
[38] [37] applied to [36].
[39] [29] applied to [38].
[40] field number 0 (counting from 0) of the WellFoundedRelation structure [39].
[41] the constant PSigma.mk at universe levels (1, 1).
[42] [41] applied to [1].
[43] [42] applied to [5].
[44] the constant HAdd.hAdd at universe levels (0, 0, 0).
[45] [44] applied to [1].
[46] [45] applied to [1].
[47] [46] applied to [1].
[48] the constant instHAdd at universe levels (0).
[49] [48] applied to [1].
[50] the constant instAddNat.
[51] [49] applied to [50].
[52] [47] applied to [51].
[53] [52] applied to [22].
[54] the constant OfNat.ofNat at universe levels (0).
[55] [54] applied to [1].
[56] the natural number literal 1.
[57] [55] applied to [56].
[58] the constant instOfNatNat.
[59] [58] applied to [56].
[60] [57] applied to [59].
[61] [53] applied to [60].
[62] [43] applied to [61].
[63] [62] applied to [17].
[64] [40] applied to [63].
[65] the constant Nat.succ.
[66] [65] applied to [22].
[67] [43] applied to [66].
[68] [65] applied to [17].
[69] [67] applied to [68].
[70] [64] applied to [69].
[71] for every explicit argument "n" of type [1], the type [70].
[72] for every explicit argument "m" of type [1], the type [71].
The type (statement) of ack._unary._proof_4 is [72].
[73] the constant id at universe levels (0).
[74] [73] applied to [70].
[75] the constant Prod.Lex at universe levels (0, 0).
[76] [75] applied to [1].
[77] [76] applied to [1].
[78] the constant LT.lt at universe levels (0).
[79] [78] applied to [1].
[80] the constant instLTNat.
[81] [79] applied to [80].
[82] [81] applied to [22].
[83] [82] applied to [17].
[84] the function of one explicit argument "x2._@.Init.WF.1007480251._hygCtx._hyg.20" of type [1], returning [83].
[85] the function of one explicit argument "x1._@.Init.WF.1007480251._hygCtx._hyg.20" of type [1], returning [84].
[86] [77] applied to [85].
[87] [86] applied to [85].
[88] [21] applied to [61].
[89] [88] applied to [17].
[90] [87] applied to [89].
[91] [21] applied to [66].
[92] [91] applied to [68].
[93] [90] applied to [92].
[94] [73] applied to [93].
[95] the constant Prod.Lex.right at universe levels (0, 0).
[96] [95] applied to [1].
[97] [96] applied to [1].
[98] [97] applied to [85].
[99] [98] applied to [85].
[100] [99] applied to [61].
[101] [100] applied to [17].
[102] [52] applied to [17].
[103] [102] applied to [60].
[104] [101] applied to [103].
[105] the constant Decidable.byContradiction.
[106] [81] applied to [17].
[107] [106] applied to [103].
[108] [105] applied to [107].
[109] the constant Nat.decLt.
[110] [109] applied to [17].
[111] [110] applied to [103].
[112] [108] applied to [111].
[113] the constant Not.
[114] [113] applied to [107].
[115] the constant Lean.Omega.Constraint.not_sat'_of_isImpossible.
[116] the constant Lean.Omega.Constraint.mk.
[117] the constant Option.some at universe levels (0).
[118] the constant Int.
[119] [117] applied to [118].
[120] [54] applied to [118].
[121] [120] applied to [56].
[122] the constant instOfNat.
[123] [122] applied to [56].
[124] [121] applied to [123].
[125] [119] applied to [124].
[126] [116] applied to [125].
[127] the natural number literal 0.
[128] [120] applied to [127].
[129] [122] applied to [127].
[130] [128] applied to [129].
[131] [119] applied to [130].
[132] [126] applied to [131].
[133] [115] applied to [132].
[134] the constant of_decide_eq_true.
[135] the constant Eq at universe levels (1).
[136] the constant Bool.
[137] [135] applied to [136].
[138] the constant Lean.Omega.Constraint.isImpossible.
[139] [138] applied to [132].
[140] [137] applied to [139].
[141] the constant Bool.true.
[142] [140] applied to [141].
[143] [134] applied to [142].
[144] the constant instDecidableEqBool.
[145] [144] applied to [139].
[146] [145] applied to [141].
[147] [143] applied to [146].
[148] the constant Decidable.decide.
[149] [148] applied to [142].
[150] [149] applied to [146].
[151] [137] applied to [150].
[152] [151] applied to [141].
[153] [73] applied to [152].
[154] the constant Eq.refl at universe levels (1).
[155] [154] applied to [136].
[156] [155] applied to [141].
[157] [153] applied to [156].
[158] [147] applied to [157].
[159] [133] applied to [158].
[160] the constant List.cons at universe levels (0).
[161] [160] applied to [118].
[162] [161] applied to [130].
[163] the constant List.nil at universe levels (0).
[164] [163] applied to [118].
[165] [162] applied to [164].
[166] [159] applied to [165].
[167] the constant Lean.Omega.Coeffs.ofList.
[168] the constant Nat.cast at universe levels (0).
[169] [168] applied to [118].
[170] the constant instNatCastInt.
[171] [169] applied to [170].
[172] [171] applied to [22].
[173] [161] applied to [172].
[174] [173] applied to [164].
[175] [167] applied to [174].
[176] [166] applied to [175].
[177] the constant Lean.Omega.tidy_sat.
[178] the constant Option.none at universe levels (0).
[179] [178] applied to [118].
[180] [126] applied to [179].
[181] [177] applied to [180].
[182] [181] applied to [165].
[183] [182] applied to [175].
[184] the constant Lean.Omega.Constraint.addInequality_sat.
[185] the constant Neg.neg at universe levels (0).
[186] [185] applied to [118].
[187] the constant Int.instNegInt.
[188] [186] applied to [187].
[189] [188] applied to [124].
[190] [184] applied to [189].
[191] [190] applied to [165].
[192] [191] applied to [175].
[193] the constant le_of_le_of_eq at universe levels (0).
[194] [193] applied to [118].
[195] [194] applied to [130].
[196] the constant HSub.hSub at universe levels (0, 0, 0).
[197] [196] applied to [118].
[198] [197] applied to [118].
[199] [198] applied to [118].
[200] the constant instHSub at universe levels (0).
[201] [200] applied to [118].
[202] the constant Int.instSub.
[203] [201] applied to [202].
[204] [199] applied to [203].
[205] [204] applied to [172].
[206] [171] applied to [61].
[207] [205] applied to [206].
[208] [195] applied to [207].
[209] the constant Lean.Omega.LinearCombo.eval.
[210] the constant Lean.Omega.LinearCombo.
[211] [196] applied to [210].
[212] [211] applied to [210].
[213] [212] applied to [210].
[214] [200] applied to [210].
[215] the constant Lean.Omega.LinearCombo.instSub.
[216] [214] applied to [215].
[217] [213] applied to [216].
[218] the constant Lean.Omega.LinearCombo.mk.
[219] [218] applied to [130].
[220] [161] applied to [124].
[221] [220] applied to [164].
[222] [219] applied to [221].
[223] [217] applied to [222].
[224] [218] applied to [124].
[225] [224] applied to [221].
[226] [223] applied to [225].
[227] [209] applied to [226].
[228] [227] applied to [175].
[229] [208] applied to [228].
[230] the constant Int.instLEInt.
[231] [229] applied to [230].
[232] the constant Int.sub_nonneg_of_le.
[233] [232] applied to [172].
[234] [233] applied to [206].
[235] the constant Lean.Omega.Int.ofNat_le_of_le.
[236] [235] applied to [61].
[237] [236] applied to [22].
[238] the constant Nat.le_of_not_lt.
[239] [238] applied to [22].
[240] [239] applied to [61].
[241] [240] applied to [17].
[242] [237] applied to [241].
[243] [234] applied to [242].
[244] [231] applied to [243].
[245] the constant Eq.trans at universe levels (1).
[246] [245] applied to [118].
[247] [246] applied to [207].
[248] the constant Lean.Omega.LinearCombo.coordinate.
[249] [55] applied to [127].
[250] [58] applied to [127].
[251] [249] applied to [250].
[252] [248] applied to [251].
[253] [209] applied to [252].
[254] [253] applied to [175].
[255] [204] applied to [254].
[256] [44] applied to [210].
[257] [256] applied to [210].
[258] [257] applied to [210].
[259] [48] applied to [210].
[260] the constant Lean.Omega.LinearCombo.instAdd.
[261] [259] applied to [260].
[262] [258] applied to [261].
[263] [262] applied to [222].
[264] [224] applied to [164].
[265] [263] applied to [264].
[266] [209] applied to [265].
[267] [266] applied to [175].
[268] [255] applied to [267].
[269] [247] applied to [268].
[270] [269] applied to [228].
[271] the constant Lean.Omega.Int.sub_congr.
[272] [271] applied to [172].
[273] [272] applied to [254].
[274] [273] applied to [206].
[275] [274] applied to [267].
[276] the constant Eq.symm at universe levels (1).
[277] [276] applied to [118].
[278] [277] applied to [254].
[279] [278] applied to [172].
[280] the constant Lean.Omega.LinearCombo.coordinate_eval_0.
[281] [280] applied to [172].
[282] [281] applied to [164].
[283] [279] applied to [282].
[284] [275] applied to [283].
[285] [246] applied to [206].
[286] [44] applied to [118].
[287] [286] applied to [118].
[288] [287] applied to [118].
[289] [48] applied to [118].
[290] the constant Int.instAdd.
[291] [289] applied to [290].
[292] [288] applied to [291].
[293] [292] applied to [172].
[294] [171] applied to [60].
[295] [293] applied to [294].
[296] [285] applied to [295].
[297] [296] applied to [267].
[298] the constant Int.natCast_add.
[299] [298] applied to [22].
[300] [299] applied to [60].
[301] [297] applied to [300].
[302] [246] applied to [295].
[303] [292] applied to [254].
[304] [209] applied to [264].
[305] [304] applied to [175].
[306] [303] applied to [305].
[307] [302] applied to [306].
[308] [307] applied to [267].
[309] the constant Lean.Omega.Int.add_congr.
[310] [309] applied to [172].
[311] [310] applied to [254].
[312] [311] applied to [294].
[313] [312] applied to [305].
[314] [313] applied to [283].
[315] [135] applied to [118].
[316] [315] applied to [294].
[317] [316] applied to [305].
[318] [73] applied to [317].
[319] [154] applied to [118].
[320] [319] applied to [294].
[321] [318] applied to [320].
[322] [314] applied to [321].
[323] [308] applied to [322].
[324] [277] applied to [267].
[325] [209] applied to [222].
[326] [325] applied to [175].
[327] [292] applied to [326].
[328] [327] applied to [305].
[329] [324] applied to [328].
[330] the constant Lean.Omega.LinearCombo.add_eval.
[331] [330] applied to [222].
[332] [331] applied to [264].
[333] [332] applied to [175].
[334] [329] applied to [333].
[335] [323] applied to [334].
[336] [301] applied to [335].
[337] [284] applied to [336].
[338] [270] applied to [337].
[339] [277] applied to [228].
[340] [204] applied to [326].
[341] [209] applied to [225].
[342] [341] applied to [175].
[343] [340] applied to [342].
[344] [339] applied to [343].
[345] the constant Lean.Omega.LinearCombo.sub_eval.
[346] [345] applied to [222].
[347] [346] applied to [225].
[348] [347] applied to [175].
[349] [344] applied to [348].
[350] [338] applied to [349].
[351] [244] applied to [350].
[352] [192] applied to [351].
[353] [183] applied to [352].
[354] [176] applied to [353].
[355] the function of one explicit argument "a._@._internal.0.Features.3103486730._hygCtx._hyg.416" of type [114], returning [354].
[356] [112] applied to [355].
[357] [104] applied to [356].
[358] [94] applied to [357].
[359] [74] applied to [358].
[360] the function of one explicit argument "n" of type [1], returning [359].
[361] the function of one explicit argument "m" of type [1], returning [360].
The value (proof or definition) of ack._unary._proof_4 is [361].
```

