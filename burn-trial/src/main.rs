use burn::nn::{Linear, LinearConfig, Relu};
use burn::prelude::*; // prelude：Tensor, Device, Moduleなど頻繁に使うアイテム

#[derive(Module, Debug)]
struct Mlp {
    hidden: Linear,
    activation: Relu,
    output: Linear,
}

impl Mlp {
    fn new(device: &Device) -> Self {
        Self {
            hidden: LinearConfig::new(784, 128).init(device),
            activation: Relu::new(),
            output: LinearConfig::new(128, 10).init(device),
        }
    }

    fn forward(&self, input: Tensor<2>) -> Tensor<2> {
        let x = self.activation.forward(self.hidden.forward(input));
        self.output.forward(x)
    }
}

fn main() {
    let device = Device::default();
    let model = Mlp::new(&device);

    let input = Tensor::zeros([32, 784], &device);
    let logits = model.forward(input);
    println!("{}", logits);
}
