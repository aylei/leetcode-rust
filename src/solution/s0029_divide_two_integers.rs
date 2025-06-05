/**
 * [29] Divide Two Integers
 *
 * Given two integers dividend and divisor, divide two integers without using multiplication, division and mod operator.
 *
 * Return the quotient after dividing dividend by divisor.
 *
 * The integer division should truncate toward zero.
 *
 * Example 1:
 *
 *
 * Input: dividend = 10, divisor = 3
 * Output: 3
 *
 * Example 2:
 *
 *
 * Input: dividend = 7, divisor = -3
 * Output: -2
 *
 * Note:
 *
 *
 * 	Both dividend and divisor will be 32-bit signed integers.
 * 	The divisor will never be 0.
 * 	Assume we are dealing with an environment which could only store integers within the 32-bit signed integer range: [-2^31,  2^31 - 1]. For the purpose of this problem, assume that your function returns 2^31 - 1 when the division result overflows.
 *
 *
 */
pub struct Solution {}

// problem: https://leetcode.com/problems/divide-two-integers/
// discuss: https://leetcode.com/problems/divide-two-integers/discuss/?currentPage=1&orderBy=most_votes&query=

// submission codes start here

impl Solution {
    pub fn divide(dividend: i32, divisor: i32) -> i32 {
        if dividend == i32::MIN && divisor == -1 {
            return i32::MAX;
        }
        let mut dividend = dividend as i64;
        let mut divisor = divisor as i64;
        let negative = (dividend < 0) ^ (divisor < 0); 
        dividend = dividend.abs();
        divisor = divisor.abs();

        let mut quotient: i64 = 0;
        while dividend >= divisor {
            let mut temp = divisor;
            let mut multiple = 1;

            while dividend >= (temp << 1) {
                temp <<= 1;
                multiple <<= 1;
            }

            dividend -= temp;
            quotient += multiple;
        }

        if negative {
            -(quotient as i32)
        } else {
            quotient as i32
        }
    }
}


// submission codes end

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_29() {}
}
