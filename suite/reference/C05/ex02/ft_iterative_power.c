int ft_iterative_power(int nb, int power)
{
    if (power < 0)
        return (0);
    if (power == 0)
        return (1);
    {
	int r;
	int i;
	r = 1;
	i = 0;
	while (i < power)
	{
		r = r * nb;
		i++;
	}
	return (r);
}
}
