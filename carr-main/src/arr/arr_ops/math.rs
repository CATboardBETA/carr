use crate::backend::InMemBackend;
use crate::prelude::*;

macro_rules! math_op {
    ($T:ident in [$ty:ty], $($func:item)+) => {
        const _: () = {
            type $T = $ty;
            impl<B: Backend<$ty>, const D: &'static [usize]> Arr<B, $ty, D> {
                $($func)+
            }
        };
    };
    ($T:ident in [$ty:ty, $($rest:ty),+], $($func:item)+) => {
        math_op!($T in [$ty], $($func)*);
        math_op!($T in [$($rest),+], $($func)*);
    }
}

// Functions only available for floats
math_op!(T in [f32, f64],
    /// Computes the elementwise sine.
    pub fn sin<B2: InMemBackend<T>>(&self) -> Arr<B2, T, D> {
        self.into_iter().map(|x| T::sin(*x)).collect()
    }

    /// Computes the elementwise cosine.
    pub fn cos<B2: InMemBackend<T>>(&self) -> Arr<B2, T, D> {
        self.into_iter().map(|x| T::cos(*x)).collect()
    }

    /// Computes the elementwise tangent.
    pub fn tan<B2: InMemBackend<T>>(&self) -> Arr<B2, T, D> {
        self.into_iter().map(|x| T::tan(*x)).collect()
    }

    /// Computes the elementwise cosecant.
    pub fn csc(&self) -> Arr<Vec<T>, T, D> {
        self.sin::<Vec<_>>().reciprocal()
    }

    /// Computes the elementwise secant.
    pub fn sec(&self) -> Arr<Vec<T>, T, D> {
        self.cos::<Vec<_>>().reciprocal()
    }

    /// Computes the elementwise cotangent.
    pub fn cot(&self) -> Arr<Vec<T>, T, D> {
        self.tan::<Vec<_>>().reciprocal()
    }

    /// Rounds to the nearest integer, elementwise.
    pub fn round<B2: InMemBackend<T>>(&self) -> Arr<B2, T, D> {
        self.into_iter().map(|x| T::round(*x)).collect()
    }

    /// Rounds the array in-place
    pub fn round_in_place(&mut self) where B: InMemBackend<T> {
        *self = self.round();
    }

    /// Floors each value, elementwise.
    pub fn floor<B2: InMemBackend<T>>(&self) -> Arr<B2, T, D> {
        self.into_iter().map(|x| T::floor(*x)).collect()
    }

    /// Floors the array in-place
    pub fn floor_in_place(&mut self) where B: InMemBackend<T> {
        *self = self.floor();
    }

    /// Takes the ceiling of each value, elementwise.
    pub fn ceil<B2: InMemBackend<T>>(&self) -> Arr<B2, T, D> {
        self.into_iter().map(|x| T::ceil(*x)).collect()
    }

    /// Takes the ceiling of the array in-place
    pub fn ceil_in_place(&mut self) where B: InMemBackend<T> {
        *self = self.round();
    }

    /// Truncates off any decimals from the array
    pub fn trunc<B2: InMemBackend<T>>(&self) -> Arr<B2, T, D> {
        self.into_iter().map(|x| T::trunc(*x)).collect()
    }

    /// Truncates off any decimals from the array in-place.
    pub fn trunc_in_place(&mut self) where B: InMemBackend<T> {
        *self = self.trunc();
    }

    /// Returns the fractional part for each element of the array
    pub fn fract<B2: InMemBackend<T>>(&self) -> Arr<B2, T, D> {
        self.into_iter().map(|x| x - x.floor()).collect()
    }

    /// Returns the fractional part for each element of the array, in place.
    pub fn fract_in_place(&mut self) where B: InMemBackend<T> {
        *self = self.fract();
    }

    /// Calculates the elementwise exponential function `exp(x)`
    pub fn exp<B2: InMemBackend<T>>(&self) -> Arr<B2, T, D> {
        self.into_iter().map(|x| T::exp(*x)).collect()
    }

    /// Calculates the elementwise base-2 exponential function `2^x`
    pub fn exp2<B2: InMemBackend<T>>(&self) -> Arr<B2, T, D> {
        self.into_iter().map(|x| T::exp2(*x)).collect()
    }

    /// Calculates the elementwise natural logarithmic function `ln x`
    pub fn ln<B2: InMemBackend<T>>(&self) -> Arr<B2, T, D> {
        self.into_iter().map(|x| T::ln(*x)).collect()
    }

    /// Calculates the elementwise base-2 logarithmic function `log2 x`
    pub fn log2<B2: InMemBackend<T>>(&self) -> Arr<B2, T, D> {
        self.into_iter().map(|x| T::log2(*x)).collect()
    }

    /// Takes the elementwise reciprocal, i.e. `1 / x`
    pub fn reciprocal(self) -> Arr<Vec<T>, T, D> {
        Arr::<Vec<_>, T, D>::new_ones() / self
    }

    /// Raises `self` to the  power `other`, elementwise
    pub fn pow<B2: Backend<T>, B3: InMemBackend<T>>(&self, other: &Arr<B2, T, D>, ) -> Arr<B3, T, D> {
        self.into_iter().zip(other).map(|(b, e)| T::powf(*b, *e)).collect()
    }

    /// Takes the square root of `self`, elementwise
    pub fn sqrt<B2: InMemBackend<T>>(&self) -> Arr<B2, T, D> {
        self.into_iter().map(|x| T::sqrt(*x)).collect()
    }
);

// Functions applicable to all signed numerical types
math_op!(
    T in [f32, f64, i8, i16, i32, i64, i128],

    /// Calculates the elementwise signum.
    pub fn signum<B2: InMemBackend<T>>(&self) -> Arr<B2, T, D> {
        self.into_iter().map(|x| T::signum(*x)).collect()
    }
);

// Functions applicable to all integral types
math_op!(
    T in [u8, u16, u32, u64, u128, i8, i16, i32, i64, i128],

    /// Raises `self` to the integer power `other`, elementwise
    pub fn pow<B2: Backend<u32>, B3: InMemBackend<T>>(&self, other: &Arr<B2, u32, D>, ) -> Arr<B3, T, D> {
        self.into_iter().zip(other).map(|(b, e)| T::pow(*b, *e)).collect()
    }

    /// Takes the square root of `self`, elementwise
    pub fn sqrt<B2: InMemBackend<T>>(&self) -> Arr<B2, T, D> {
        self.into_iter().map(|x| T::isqrt(*x)).collect()
    }
);