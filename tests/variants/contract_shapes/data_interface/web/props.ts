interface Props {
  name: string;
  age: number;
}

export function greet(props: Props): string {
  return props.name + props.age;
}
