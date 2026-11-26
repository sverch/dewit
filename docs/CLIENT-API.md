# Client API

This defines the interface that clients must use to communicate with the core.

A request is a list of resources. Each resource has a client chosen `name`, a
`type`, and a map of `fields`.

The overall structure looks like this:

```json
[
  {
    "name": "my_vpc",
    "type": "aws:ec2:vpc",
    "fields": {
      "cidr_block": "10.0.0.0/16"
    }
  },
  {
    "name": "my_subnet",
    "type": "aws:ec2:subnet",
    "fields": {
      "cidr_block": "10.0.1.0/24",
      "availability_zone": "us-east-1a",
      "vpc_id": {
        "$ref": {
          "name": "my_vpc",
          "type": "aws:ec2:vpc",
          "field": "id"
        }
      }
    }
  },
  {
    "name": "my_instance",
    "type": "aws:ec2:instance",
    "fields": {
      "ami": "ami-0abcdef1234567890",
      "instance_type": "t3.micro",
      "associate_public_ip_address": true,
      "tags": {
        "Name": "web"
      },
      "subnet_id": {
        "$ref": {
          "name": "my_subnet",
          "type": "aws:ec2:subnet",
          "field": "id"
        }
      }
    }
  }
]
```

A field value is either a literal or a reference. A reference is an object
with a single `$ref` key, which refers to an output field of another resource,
using `name`, `type`, and `field` to identify it. A resource is uniquely
identified by `name` and `type`, not only `name`.

References are what the core uses to order deployment. In the example above
the VPC is deployed first, then the subnet, then the instance.
