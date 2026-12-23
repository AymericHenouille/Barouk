pub trait ResolveWidget {
    type Output;

    fn try_to_resolve(&self) -> Option<Self::Output>;
}
