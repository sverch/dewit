# Client API

This defines the interface that clients must use to communicate with the core.

A request is an object with a `resources` list. Each resource has a
`resource_id`, which is a client chosen `name` plus a `type`, and a map of
`fields`.

The overall structure looks like this:

```json
{
  "resources": [
    {
      "resource_id": {
        "name": "my_vpc",
        "type": "aws:ec2:vpc"
      },
      "fields": {
        "cidr_block": { "$literal": "10.0.0.0/16" }
      }
    },
    {
      "resource_id": {
        "name": "my_subnet",
        "type": "aws:ec2:subnet"
      },
      "fields": {
        "cidr_block": { "$literal": "10.0.1.0/24" },
        "availability_zone": { "$literal": "us-east-1a" },
        "vpc_id": {
          "$reference": {
            "resource_id": {
              "name": "my_vpc",
              "type": "aws:ec2:vpc"
            },
            "field": "id"
          }
        }
      }
    },
    {
      "resource_id": {
        "name": "my_instance",
        "type": "aws:ec2:instance"
      },
      "fields": {
        "ami": { "$literal": "ami-0abcdef1234567890" },
        "instance_type": { "$literal": "t3.micro" },
        "associate_public_ip_address": { "$literal": true },
        "tags": { "$literal": { "Name": "web" } },
        "subnet_id": {
          "$reference": {
            "resource_id": {
              "name": "my_subnet",
              "type": "aws:ec2:subnet"
            },
            "field": "id"
          }
        }
      }
    }
  ]
}
```

Every field value is tagged. There are four tags:

- `$reference` refers to an output field of another resource, using a
  `resource_id` and a `field` to identify it. A resource is uniquely identified
  by `name` and `type`, not only `name`.
- `$literal` is verbatim JSON. Nothing inside it is interpreted, so a literal
  that happens to contain a `$reference` key is just data.
- `$list` is a list whose elements are themselves tagged.
- `$map` is a map whose values are themselves tagged.

Use `$list` and `$map` where a reference can appear inside a structure, and
`$literal` where the whole structure is fixed:

```json
"security_group_ids": {
  "$list": [
    {
      "$reference": {
        "resource_id": {
          "name": "my_sg",
          "type": "aws:ec2:security_group"
        },
        "field": "id"
      }
    }
  ]
}
```

References are what the core uses to order deployment. In the example above
the VPC is deployed first, then the subnet, then the instance.

## Schema

The types in `crates/client-api` are the source of truth. To print the JSON
schema:

```
cargo run --bin schema
```
